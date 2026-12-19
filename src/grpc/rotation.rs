use crate::grpc::proto::anima::v1::{
    node_service_client::NodeServiceClient, RenewCertificateRequest,
};
use crate::grpc::tls::{generate_ed25519_csr, TlsState};
use std::sync::Arc;
use std::time::Duration;
use tokio::fs;
use tonic::transport::Channel;

pub fn spawn_proactive_rotation_task(
    tls_state: Arc<TlsState>,
    node_id: String,
    scope: String,
    active_channel: Channel,
) {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(300));

        loop {
            ticker.tick().await;

            let ratio = match tls_state.elapsed_lifetime_ratio().await {
                Ok(r) => r,
                Err(e) => {
                    tracing::warn!("Unable to inspect certificate validity window: {e}");
                    continue;
                }
            };

            // Trigger renewal between 50% and 70% of certificate lifetime
            if ratio >= 0.60 {
                tracing::info!(
                    elapsed_pct = format!("{:.1}%", ratio * 100.0),
                    "Certificate reached renewal window; initiating zero-downtime rotation"
                );

                if let Err(e) =
                    rotate_certificate(&tls_state, &node_id, &scope, active_channel.clone()).await
                {
                    tracing::error!("Certificate auto-rotation attempt failed: {e}");
                }
            }
        }
    });
}

async fn rotate_certificate(
    tls_state: &TlsState,
    node_id: &str,
    scope: &str,
    channel: Channel,
) -> anyhow::Result<()> {
    let (new_key_pem, csr_pem) = generate_ed25519_csr(node_id, scope)?;

    let mut client = NodeServiceClient::new(channel);
    let resp = client
        .renew_certificate(RenewCertificateRequest {
            csr_pem: csr_pem.into_bytes(),
        })
        .await?
        .into_inner();

    let dir = &tls_state.cert_dir;
    fs::write(dir.join("node.key.tmp"), new_key_pem.as_bytes()).await?;
    fs::write(dir.join("node.crt.tmp"), &resp.node_cert_pem).await?;
    fs::write(dir.join("ca.crt.tmp"), &resp.ca_cert_pem).await?;

    fs::rename(dir.join("node.key.tmp"), dir.join("node.key")).await?;
    fs::rename(dir.join("node.crt.tmp"), dir.join("node.crt")).await?;
    fs::rename(dir.join("ca.crt.tmp"), dir.join("ca.crt")).await?;

    // Hot-swap rustls::ServerConfig without interrupting existing connections
    tls_state.reload_from_disk().await?;
    Ok(())
}
