// src/grpc/mod.rs
pub mod proto {
    pub mod anima {
        pub mod v1 {
            tonic::include_proto!("anima.v1");
        }
    }
}
pub mod rotation;
pub mod services;
pub mod tls;

use arc_swap::ArcSwap;
use proto::anima::v1::{
    bootstrap_service_server::BootstrapServiceServer,
    node_service_server::NodeServiceServer,
};
use rustls::ServerConfig;
use sea_orm::DatabaseConnection;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::fs;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, Mutex, Notify};
use tokio_rustls::server::TlsStream;
use tokio_rustls::TlsAcceptor;
use tonic::service::interceptor::InterceptedService;
use tonic::transport::server::{Connected, TcpConnectInfo, TlsConnectInfo};
use tonic::transport::Server;

use rustls::pki_types::CertificateDer;
use tokio_stream::wrappers::ReceiverStream;

/// Custom connection metadata carrying peer mTLS certificates into Tonic request extensions.
#[derive(Clone, Debug, Default)]
pub struct NodeConnectInfo {
    pub peer_certs: Option<Vec<CertificateDer<'static>>>,
}

struct HotTlsStream(TlsStream<TcpStream>);

impl Connected for HotTlsStream {
    type ConnectInfo = NodeConnectInfo;

    fn connect_info(&self) -> Self::ConnectInfo {
        let (_, session) = self.0.get_ref();
        let peer_certs = session
            .peer_certificates()
            .map(|certs| certs.iter().map(|c| c.clone().into_owned()).collect());
        NodeConnectInfo { peer_certs }
    }
}

impl tokio::io::AsyncRead for HotTlsStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_read(cx, buf)
    }
}

impl tokio::io::AsyncWrite for HotTlsStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.0).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_shutdown(cx)
    }
}


fn accept_hot_tls(
    listener: TcpListener,
    config_swap: Arc<ArcSwap<ServerConfig>>,
) -> ReceiverStream<Result<HotTlsStream, std::io::Error>> {
    let (tx, rx) = mpsc::channel(128);

    tokio::spawn(async move {
        loop {
            let (tcp, _) = match listener.accept().await {
                Ok(conn) => conn,
                Err(e) => {
                    tracing::warn!("gRPC TCP accept error: {e}");
                    continue;
                }
            };

            let acceptor = TlsAcceptor::from(config_swap.load_full());
            let tx_clone = tx.clone();

            tokio::spawn(async move {
                match acceptor.accept(tcp).await {
                    Ok(stream) => {
                        let _ = tx_clone.send(Ok(HotTlsStream(stream))).await;
                    }
                    Err(e) => tracing::debug!("mTLS handshake failed: {e}"),
                }
            });
        }
    });

    ReceiverStream::new(rx)
}


/// Offline CLI fallback: writes `node.key` + `node.csr` and prints PEM blob to stdout.
pub async fn run_offline_csr_cli(cert_dir: &Path, node_id: &str) -> anyhow::Result<()> {
    fs::create_dir_all(cert_dir).await?;
    let (priv_key, csr_pem) = tls::generate_ed25519_csr(node_id, "anima-node")?;

    let key_path = cert_dir.join("node.key");
    let csr_path = cert_dir.join("node.csr");
    fs::write(&key_path, priv_key).await?;
    fs::write(&csr_path, &csr_pem).await?;

    println!("Saved private key: {}", key_path.display());
    println!("Saved CSR file:    {}\n", csr_path.display());
    println!("{csr_pem}");
    println!("Sign node.csr with your CA and copy node.crt + ca.crt into {}", cert_dir.display());
    Ok(())
}

/// Runs the gRPC server lifecycle: Ephemeral Bootstrap TLS if unconfigured, then mTLS Node Server.
pub async fn run_grpc_node(
    db: DatabaseConnection,
    cert_dir: PathBuf,
    grpc_addr: SocketAddr,
) -> anyhow::Result<()> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let is_configured = cert_dir.join("node.crt").exists()
        && cert_dir.join("node.key").exists()
        && cert_dir.join("ca.crt").exists();

    // Phase 1: Unconfigured Startup -> Ephemeral Bootstrap TLS
    if !is_configured {
        let (bootstrap_cfg, token, fingerprint) = tls::create_ephemeral_bootstrap_tls()?;
        println!("================================================================");
        println!("ANIMA NODE UNCONFIGURED - BOOTSTRAP WIZARD ACTIVE");
        println!("gRPC Endpoint: https://{}", grpc_addr);
        println!("token:{token}:sha256:{fingerprint}");
        println!("================================================================");

        let done = Arc::new(Notify::new());
        let handler = BootstrapServiceServer::new(services::BootstrapHandler {
            expected_token: token,
            cert_dir: cert_dir.clone(),
            staged_private_key: Mutex::new(None),
            enrollment_complete: done.clone(),
        });

        let listener = TcpListener::bind(grpc_addr).await?;
        let swap = Arc::new(ArcSwap::from(bootstrap_cfg));

        Server::builder()
            .add_service(handler)
            .serve_with_incoming_shutdown(accept_hot_tls(listener, swap), done.notified())
            .await?;

        tracing::info!("Bootstrap enrollment complete; transitioning to mTLS");
    }

    // Phase 2: Configured Startup -> Hot-Reloadable mTLS + Decoupled Bulk Workers
    let node_crt = fs::read(cert_dir.join("node.crt")).await?;
    let node_key = fs::read(cert_dir.join("node.key")).await?;
    let ca_crt = fs::read(cert_dir.join("ca.crt")).await?;

    let initial_cfg = tls::build_mtls_server_config(&node_crt, &node_key, &ca_crt)?;
    let config_swap = Arc::new(ArcSwap::from(initial_cfg));
    let tls_state = Arc::new(tls::TlsState {
        server_config: config_swap.clone(),
        cert_dir,
    });

    // Bounded queue (2048 batches) + 8 concurrent bulk transaction workers
    let (bulk_tx, bulk_rx) = mpsc::channel(2048);
    services::spawn_bulk_worker_pool(db, bulk_rx, 8);

    let node_svc = InterceptedService::new(
        NodeServiceServer::new(services::NodeHandler {
            bulk_tx,
            tls_state: tls_state.clone(),
        }),
        tls::PeerIdentityInterceptor,
    );

    let listener = TcpListener::bind(grpc_addr).await?;
    tracing::info!("Anima mTLS gRPC server listening on {}", grpc_addr);

    Server::builder()
        .http2_keepalive_interval(Some(Duration::from_secs(15)))
        .http2_keepalive_timeout(Some(Duration::from_secs(5)))
        .add_service(node_svc)
        .serve_with_incoming(accept_hot_tls(listener, config_swap))
        .await?;

    Ok(())
}
