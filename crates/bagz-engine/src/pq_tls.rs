//! TLS config for every outbound HTTPS call.
//!
//! ureq 3 is built without its `ring` provider (no post-quantum key
//! exchange). This module supplies the aws-lc-rs provider: its first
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

/// ureq agent that uses the aws-lc-rs provider for every HTTPS call.
pub fn agent(timeout: std::time::Duration, user_agent: Option<&str>) -> ureq::Agent {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .unversioned_rustls_crypto_provider(provider)
        .build();
    let mut cfg = ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(timeout));
    if let Some(ua) = user_agent {
        cfg = cfg.user_agent(ua);
    }
    cfg.build().into()
}

#[cfg(test)]
mod tests {
    #[test]
    fn prefers_hybrid_mlkem() {
        let cfg = super::client_config();
        let first = cfg.crypto_provider().kx_groups.first().expect("kx groups").name();
        assert_eq!(first, rustls::NamedGroup::X25519MLKEM768);
    }

    /// Live check: Cloudflare reports the key exchange it saw.
    /// Run with `cargo test -p bagz-engine live_kex -- --ignored`.
    #[test]
    #[ignore]
    fn live_kex_is_hybrid() {
        let agent = super::agent(std::time::Duration::from_secs(20), None);
        let body = agent
            .get("https://www.cloudflare.com/cdn-cgi/trace")
            .call()
            .expect("request")
            .body_mut()
            .read_to_string()
            .expect("body");
        assert!(body.contains("kex=X25519MLKEM768"), "{body}");
    }
}
