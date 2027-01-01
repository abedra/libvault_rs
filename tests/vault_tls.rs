//! Tests against a real Vault over TLS, on port 8201. See `AGENTS.md` for how to
//! start the server and get its CA certificate.
//!
//! Trust is a property of the whole process, so the two tests need opposite
//! environments and must be run by separate commands.

mod common;

use std::error::Error;

use libvault_rs::{client::vault::VaultHttpClient, sys::requests::health};

fn vault_client() -> VaultHttpClient {
    VaultHttpClient::new("localhost", 8201, true, None::<String>)
}

/// Run with `SSL_CERT_FILE` set to the Vault CA certificate.
#[tokio::test]
#[ignore = "needs a TLS Vault server and SSL_CERT_FILE"]
async fn health_succeeds_when_ca_is_trusted() {
    let response = health(&vault_client())
        .await
        .expect("health failed; is SSL_CERT_FILE the CA of the running server?");

    assert!(response.initialized);
    assert!(!response.sealed);
    assert_eq!(common::pinned_vault_version(), response.version);
}

/// Run without `SSL_CERT_FILE`.
#[tokio::test]
#[ignore = "needs a TLS Vault server and no SSL_CERT_FILE"]
async fn health_fails_when_ca_is_not_trusted() {
    // The library's error does not say why a request failed, and a server that
    // is down would also give an error. So first check, with the same TLS
    // defaults, that the server answers and its certificate is what is refused.
    let error = reqwest::get("https://localhost:8201/v1/sys/health")
        .await
        .expect_err("the Vault CA is trusted; run this test without SSL_CERT_FILE");
    let mut causes = format!("{error:?}");
    let mut source = error.source();
    while let Some(cause) = source {
        causes.push_str(&format!(": {cause}"));
        source = cause.source();
    }
    assert!(causes.contains("UnknownIssuer"), "{causes}");

    let response = health(&vault_client()).await;

    assert!(response.is_err(), "{response:?}");
}
