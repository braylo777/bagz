//! TLS config for every outbound HTTPS call.
//!
//! ureq 2 builds its own rustls config with the `ring` provider, which has no
//! post-quantum key exchange. This config uses the aws-lc-rs provider: its first
//! key-exchange group is the hybrid X25519MLKEM768 (classical X25519 stays as
//! fallback). NSA PQC advisory (2026-12-02), actions 2 and 5.

use std::sync::{Arc, OnceLock};

static CONFIG: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();

/// Shared client config: aws-lc-rs provider, safe TLS versions, webpki roots.
pub fn client_config() -> Arc<rustls::ClientConfig> {
    CONFIG
        .get_or_init(|| {
            let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
            let roots = rustls::RootCertStore {
                roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
            };
            Arc::new(
                rustls::ClientConfig::builder_with_provider(provider)
                    .with_safe_default_protocol_versions()
                    .expect("TLS versions")
                    .with_root_certificates(roots)
                    .with_no_client_auth(),
            )
        })
        .clone()
}

#[cfg(test)]
mod tests {
    #[test]
    fn prefers_hybrid_mlkem() {
        let cfg = super::client_config();
        let first = cfg.crypto_provider().kx_groups.first().expect("kx groups").name();
        assert_eq!(first, rustls::NamedGroup::X25519MLKEM768);
    }
}
