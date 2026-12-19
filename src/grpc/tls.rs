use arc_swap::ArcSwap;
use rcgen::{CertificateParams, DistinguishedName, DnType, KeyPair, PKCS_ED25519};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::server::WebPkiClientVerifier;
use rustls::{RootCertStore, ServerConfig};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::fs;
use tonic::service::Interceptor;
use tonic::{Request, Status};
use x509_parser::prelude::*;

#[derive(Clone, Debug)]
pub struct PeerIdentity {
    pub node_id: String,
    pub scope: String,
    pub serial_number: String,
}

/// Generates an Ed25519 private key (kept locally) and a PEM-encoded CSR.
pub fn generate_ed25519_csr(node_id: &str, scope: &str) -> anyhow::Result<(String, String)> {
    let key_pair = KeyPair::generate_for(&PKCS_ED25519)?;
    let mut params = CertificateParams::new(vec![node_id.to_string()])?;

    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, node_id);
    dn.push(DnType::OrganizationalUnitName, scope);
    params.distinguished_name = dn;

    let csr = params.serialize_request(&key_pair)?;
    Ok((key_pair.serialize_pem(), csr.pem()?))
}

/// Generates an in-memory self-signed TLS certificate + one-time setup token + SHA-256 fingerprint.
pub fn create_ephemeral_bootstrap_tls() -> anyhow::Result<(Arc<ServerConfig>, String, String)> {
    let key_pair = KeyPair::generate_for(&PKCS_ED25519)?;
    let params = CertificateParams::new(vec!["anima-bootstrap.local".to_string()])?;
    let cert = params.self_signed(&key_pair)?;

    let cert_der = cert.der().clone();
    let fingerprint = hex::encode(Sha256::digest(cert_der.as_ref()));

    let mut raw_token = [0u8; 24];
    rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut raw_token);
    let setup_token = hex::encode(raw_token);

    let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));
    let mut server_config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(vec![cert_der], key_der)?;
    server_config.alpn_protocols = vec![b"h2".to_vec()];

    Ok((Arc::new(server_config), setup_token, fingerprint))
}

/// Builds a strict mTLS ServerConfig requiring client certificates signed by `ca.crt`.
pub fn build_mtls_server_config(
    node_cert_pem: &[u8],
    node_key_pem: &[u8],
    ca_cert_pem: &[u8],
) -> anyhow::Result<Arc<ServerConfig>> {
    let certs: Vec<CertificateDer<'static>> =
        rustls_pemfile::certs(&mut &*node_cert_pem).collect::<Result<_, _>>()?;
    let key = rustls_pemfile::private_key(&mut &*node_key_pem)?
        .ok_or_else(|| anyhow::anyhow!("Missing private key in node.key"))?;

    let mut root_store = RootCertStore::empty();
    for ca in rustls_pemfile::certs(&mut &*ca_cert_pem) {
        root_store.add(ca?)?;
    }

    let verifier = WebPkiClientVerifier::builder(Arc::new(root_store)).build()?;

    let mut server_config = ServerConfig::builder()
        .with_client_cert_verifier(verifier)
        .with_single_cert(certs, key)?;
    server_config.alpn_protocols = vec![b"h2".to_vec()];

    Ok(Arc::new(server_config))
}

/// Holds the hot-reloadable `ArcSwap<ServerConfig>` and certificate paths.
pub struct TlsState {
    pub server_config: Arc<ArcSwap<ServerConfig>>,
    pub cert_dir: PathBuf,
}

impl TlsState {
    pub async fn reload_from_disk(&self) -> anyhow::Result<()> {
        let cert = fs::read(self.cert_dir.join("node.crt")).await?;
        let key = fs::read(self.cert_dir.join("node.key")).await?;
        let ca = fs::read(self.cert_dir.join("ca.crt")).await?;

        let updated = build_mtls_server_config(&cert, &key, &ca)?;
        self.server_config.store(updated);
        tracing::info!("Atomically swapped active rustls::ServerConfig via ArcSwap");
        Ok(())
    }

    /// Returns the fraction of certificate lifetime elapsed (0.0 = fresh, 1.0 = expired).
    pub async fn elapsed_lifetime_ratio(&self) -> anyhow::Result<f64> {
        let cert_pem = fs::read(self.cert_dir.join("node.crt")).await?;
        let (_, pem) = parse_x509_pem(&cert_pem)?;
        let (_, x509) = parse_x509_certificate(&pem.contents)?;

        let start = x509.validity().not_before.timestamp();
        let end = x509.validity().not_after.timestamp();
        let now = chrono::Utc::now().timestamp();

        let total = (end - start).max(1) as f64;
        let elapsed = (now - start).max(0) as f64;
        Ok(elapsed / total)
    }
}

/// Tonic interceptor extracting `node_id` (CN), `scope` (OU), and `serial_number` from client mTLS certs.
#[derive(Clone)]
pub struct PeerIdentityInterceptor;

use crate::grpc::NodeConnectInfo;

impl Interceptor for PeerIdentityInterceptor {
    fn call(&mut self, mut req: Request<()>) -> Result<Request<()>, Status> {
        let conn_info: Option<NodeConnectInfo> = req.extensions().get().cloned();
        let peer_certs = conn_info
            .and_then(|info| info.peer_certs)
            .ok_or_else(|| Status::unauthenticated("Client mTLS certificate required"))?;

        let leaf = peer_certs
            .first()
            .ok_or_else(|| Status::unauthenticated("Empty client certificate chain"))?;

        let (_, parsed) = parse_x509_certificate(leaf.as_ref())
            .map_err(|_| Status::unauthenticated("Invalid X.509 client certificate"))?;

        let node_id = parsed
            .subject()
            .iter_common_name()
            .next()
            .and_then(|cn| cn.as_str().ok())
            .unwrap_or("unknown")
            .to_string();

        let scope = parsed
            .subject()
            .iter_organizational_unit()
            .next()
            .and_then(|ou| ou.as_str().ok())
            .unwrap_or("default")
            .to_string();

        let serial_number = parsed.raw_serial_as_string();

        req.extensions_mut().insert(PeerIdentity {
            node_id,
            scope,
            serial_number,
        });

        Ok(req)
    }
}

