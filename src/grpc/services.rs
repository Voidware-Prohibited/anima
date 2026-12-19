use crate::grpc::proto::anima::v1::{
    bootstrap_service_server::BootstrapService,
    node_service_server::NodeService,
    *,
};
use crate::grpc::tls::{generate_ed25519_csr, PeerIdentity, TlsState};
use sea_orm::{ConnectionTrait, DatabaseConnection, Statement, TransactionTrait};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::fs;
use tokio::sync::{mpsc, Mutex, Notify, Semaphore};
use tokio_stream::{wrappers::ReceiverStream, StreamExt};
use tonic::{Request, Response, Status, Streaming};

pub struct BootstrapHandler {
    pub expected_token: String,
    pub cert_dir: PathBuf,
    pub staged_private_key: Mutex<Option<String>>,
    pub enrollment_complete: Arc<Notify>,
}

#[tonic::async_trait]
impl BootstrapService for BootstrapHandler {
    async fn enroll_node(
        &self,
        request: Request<EnrollNodeRequest>,
    ) -> Result<Response<EnrollNodeResponse>, Status> {
        let req = request.into_inner();
        if req.setup_token != self.expected_token {
            return Err(Status::permission_denied("Invalid bootstrap setup token"));
        }

        let scope = if req.scope.is_empty() { "anima-node" } else { &req.scope };
        let (priv_key_pem, csr_pem) = generate_ed25519_csr(&req.node_id, scope)
            .map_err(|e| Status::internal(format!("Ed25519 keygen error: {e}")))?;

        // Keep private key strictly in memory until signed certs arrive
        *self.staged_private_key.lock().await = Some(priv_key_pem);

        Ok(Response::new(EnrollNodeResponse {
            csr_pem: csr_pem.into_bytes(),
        }))
    }

    async fn finalize_enrollment(
        &self,
        request: Request<FinalizeEnrollmentRequest>,
    ) -> Result<Response<FinalizeEnrollmentResponse>, Status> {
        let req = request.into_inner();
        if req.setup_token != self.expected_token {
            return Err(Status::permission_denied("Invalid bootstrap setup token"));
        }

        let priv_key_pem = self
            .staged_private_key
            .lock()
            .await
            .take()
            .ok_or_else(|| Status::failed_precondition("EnrollNode must be called first"))?;

        fs::create_dir_all(&self.cert_dir)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        let key_path = self.cert_dir.join("node.key");
        fs::write(&key_path, priv_key_pem.as_bytes())
            .await
            .map_err(|e| Status::internal(e.to_string()))?;
        fs::write(self.cert_dir.join("node.crt"), &req.node_cert_pem)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;
        fs::write(self.cert_dir.join("ca.crt"), &req.ca_cert_pem)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600)).await;
        }

        tracing::info!("Enrollment finalized; shutting down ephemeral bootstrap TLS");
        self.enrollment_complete.notify_one();

        Ok(Response::new(FinalizeEnrollmentResponse { accepted: true }))
    }
}

pub struct NodeHandler {
    pub bulk_tx: mpsc::Sender<EventBatch>,
    pub tls_state: Arc<TlsState>,
}

#[tonic::async_trait]
impl NodeService for NodeHandler {
    /// Dedicated unary RPC for urgent admin commands (restarts, drains), isolated from bulk streams.
    async fn execute_control_action(
        &self,
        request: Request<ControlActionRequest>,
    ) -> Result<Response<ControlActionResponse>, Status> {
        let peer: PeerIdentity = request
            .extensions()
            .get()
            .cloned()
            .ok_or_else(|| Status::unauthenticated("Missing mTLS PeerIdentity"))?;

        let cmd = request.into_inner();
        tracing::info!(
            node_id = %peer.node_id,
            scope = %peer.scope,
            serial = %peer.serial_number,
            command = %cmd.command,
            target = %cmd.target_id,
            "Executing urgent control action"
        );

        Ok(Response::new(ControlActionResponse {
            action_id: cmd.action_id,
            success: true,
            detail: format!("Command {} dispatched to {}", cmd.command, cmd.target_id),
        }))
    }

    async fn renew_certificate(
        &self,
        _request: Request<RenewCertificateRequest>,
    ) -> Result<Response<RenewCertificateResponse>, Status> {
        Err(Status::unimplemented("Served by upstream CA / Control Plane"))
    }

    type StreamBulkEventsStream = ReceiverStream<Result<BulkAck, Status>>;

    /// Decoupled network reader: unpacks EventBatch and forwards into bounded mpsc queue immediately.
    async fn stream_bulk_events(
        &self,
        request: Request<Streaming<EventBatch>>,
    ) -> Result<Response<Self::StreamBulkEventsStream>, Status> {
        let mut inbound = request.into_inner();
        let bulk_tx = self.bulk_tx.clone();
        let (ack_tx, ack_rx) = mpsc::channel(256);

        tokio::spawn(async move {
            while let Some(item) = inbound.next().await {
                match item {
                    Ok(batch) => {
                        let seq = batch.batch_seq;
                        // Backpressure via bounded channel; network loop never awaits DB/disk I/O
                        if bulk_tx.send(batch).await.is_err() {
                            break;
                        }
                        if ack_tx.send(Ok(BulkAck { acked_batch_seq: seq })).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        tracing::warn!("StreamBulkEvents terminated with error: {e}");
                        break;
                    }
                }
            }
        });

        Ok(Response::new(ReceiverStream::new(ack_rx)))
    }

    type BidirectionalHealthStream = ReceiverStream<Result<HealthPong, Status>>;

    /// Persistent bidirectional health stream measuring liveness, RTT, and clock skew.
    async fn bidirectional_health(
        &self,
        request: Request<Streaming<HealthPing>>,
    ) -> Result<Response<Self::BidirectionalHealthStream>, Status> {
        let peer = request.extensions().get().cloned();
        let mut inbound = request.into_inner();
        let (pong_tx, pong_rx) = mpsc::channel(64);

        tokio::spawn(async move {
            while let Some(Ok(ping)) = inbound.next().await {
                let server_now_ms = chrono::Utc::now().timestamp_millis();
                if let Some(ref p) = peer {
                    let identity: &PeerIdentity = p;
                    tracing::debug!(
                        node_id = %identity.node_id,
                        seq = ping.seq,
                        cpu = ping.cpu_percent,
                        mem = ping.memory_used_bytes,
                        "BidirectionalHealth ping received"
                    );
                }

                let pong = HealthPong {
                    seq: ping.seq,
                    echoed_sent_at_ms: ping.sent_at_ms,
                    server_now_ms,
                };

                if pong_tx.send(Ok(pong)).await.is_err() {
                    break;
                }
            }
        });

        Ok(Response::new(ReceiverStream::new(pong_rx)))
    }
}

/// Bounded worker pool committing each EventBatch in a single SeaORM transaction.
pub fn spawn_bulk_worker_pool(
    db: DatabaseConnection,
    mut rx: mpsc::Receiver<EventBatch>,
    max_concurrent_workers: usize,
) {
    let semaphore = Arc::new(Semaphore::new(max_concurrent_workers));

    tokio::spawn(async move {
        while let Some(batch) = rx.recv().await {
            let Ok(permit) = semaphore.clone().acquire_owned().await else {
                break;
            };
            let db_conn = db.clone();

            tokio::spawn(async move {
                let _permit = permit;
                if batch.events.is_empty() {
                    return;
                }
                if let Err(e) = insert_batch_txn(&db_conn, &batch).await {
                    tracing::error!(batch_seq = batch.batch_seq, "Bulk DB commit failed: {e}");
                }
            });
        }
    });
}

async fn insert_batch_txn(
    db: &DatabaseConnection,
    batch: &EventBatch,
) -> Result<(), sea_orm::DbErr> {
    let txn = db.begin().await?;

    let mut sql = String::from(
        "INSERT INTO telemetry_events (server_id, event_type, payload_json) VALUES ",
    );
    let mut params = Vec::with_capacity(batch.events.len() * 3);

    for (idx, ev) in batch.events.iter().enumerate() {
        if idx > 0 {
            sql.push_str(", ");
        }
        let offset = idx * 3;
        sql.push_str(&format!("(${}, ${}, ${})", offset + 1, offset + 2, offset + 3));
        params.push(ev.server_id.clone().into());
        params.push(ev.event_type.clone().into());
        params.push(String::from_utf8_lossy(&ev.payload_json).to_string().into());
    }

    txn.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        sql,
        params,
    ))
        .await?;

    txn.commit().await
}
