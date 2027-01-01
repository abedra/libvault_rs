//! Tests against a real Vault over plain HTTP. See `AGENTS.md` for how to start
//! the server. They change that server, so only use a disposable one.

mod common;

use std::collections::HashMap;

use libvault_rs::{
    auth::approle::requests::{ApproleCredentials, login},
    client::vault::{AuthenticatedVaultClient, VaultHttpClient},
    secrets::key_value::requests::{KeyValue, KeyValueVersion},
    sys::requests::{health, leader},
};
use reqwest::{Client, Method, StatusCode};
use serde_json::{Value, json};

const ADDRESS: &str = "http://localhost:8200/v1";
const ROOT_TOKEN: &str = "vault-plaintext-root-token";
const POLICY: &str = include_str!("../examples/policies/example.hcl");

fn vault_client() -> VaultHttpClient {
    VaultHttpClient::new("localhost", 8200, false, None::<String>)
}

/// Sends a request as root. The library cannot be used for this, because
/// `VaultClient::create` fails on Vault's empty 204 responses.
async fn root_request(method: Method, path: &str, body: Option<Value>) -> (StatusCode, String) {
    let mut request = Client::new()
        .request(method, format!("{ADDRESS}/{path}"))
        .header("X-Vault-Token", ROOT_TOKEN);
    if let Some(body) = body {
        request = request.json(&body);
    }
    let response = request.send().await.expect("is Vault running on 8200?");
    let status = response.status();
    (status, response.text().await.unwrap())
}

async fn root_ok(method: Method, path: &str, body: Option<Value>) -> Value {
    let (status, text) = root_request(method, path, body).await;
    assert!(status.is_success(), "{path}: {status} {text}");
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

/// Enables an auth method or secrets engine, unless it is there already.
async fn enable(path: &str, body: Value) {
    let (status, text) = root_request(Method::POST, path, Some(body)).await;
    assert!(
        status.is_success()
            || (status == StatusCode::BAD_REQUEST && text.contains("already in use")),
        "{path}: {status} {text}"
    );
}

/// Does what `examples/README.md` does and returns fresh AppRole credentials as
/// (role-id, secret-id). Safe to run concurrently and repeatedly.
async fn set_up() -> (String, String) {
    enable("sys/auth/approle", json!({"type": "approle"})).await;
    root_ok(
        Method::PUT,
        "sys/policies/acl/example",
        Some(json!({"policy": POLICY})),
    )
    .await;
    root_ok(
        Method::POST,
        "auth/approle/role/client",
        Some(json!({"policies": "example"})),
    )
    .await;
    enable(
        "sys/mounts/legacy",
        json!({"type": "kv", "options": {"version": "1"}}),
    )
    .await;
    root_ok(Method::POST, "legacy/hello", Some(json!({"foo": "bar"}))).await;
    root_ok(
        Method::POST,
        "secret/data/hello",
        Some(json!({"data": {"foo": "bar"}})),
    )
    .await;

    let role = root_ok(Method::GET, "auth/approle/role/client/role-id", None).await;
    let secret = root_ok(Method::POST, "auth/approle/role/client/secret-id", None).await;
    (
        role["data"]["role_id"].as_str().unwrap().to_owned(),
        secret["data"]["secret_id"].as_str().unwrap().to_owned(),
    )
}

async fn approle_client() -> AuthenticatedVaultClient {
    let (role_id, secret_id) = set_up().await;
    let vault_client = vault_client();
    let response = login(&vault_client, ApproleCredentials::new(role_id, secret_id))
        .await
        .expect("AppRole login failed");
    AuthenticatedVaultClient::new(Box::new(vault_client), response.auth.client_token)
}

fn foo_bar() -> HashMap<String, String> {
    HashMap::from([("foo".to_owned(), "bar".to_owned())])
}

#[tokio::test]
#[ignore = "needs a Vault server"]
async fn setup_can_run_concurrently_and_again() {
    futures::future::join_all((0..8).map(|_| set_up())).await;
    set_up().await;
}

#[tokio::test]
#[ignore = "needs a Vault server"]
async fn approle_login_succeeds() {
    let (role_id, secret_id) = set_up().await;

    let response = login(&vault_client(), ApproleCredentials::new(role_id, secret_id))
        .await
        .expect("AppRole login failed");

    assert!(!response.auth.client_token.is_empty());
    assert_eq!(
        Some("client"),
        response.auth.metadata.get("role_name").map(String::as_str)
    );
    assert!(response.auth.token_policies.contains(&"example".to_owned()));
}

#[tokio::test]
#[ignore = "needs a Vault server"]
async fn approle_login_with_wrong_secret_fails() {
    let (role_id, _) = set_up().await;

    let response = login(&vault_client(), ApproleCredentials::new(role_id, "wrong")).await;

    assert!(response.is_err(), "{response:?}");
}

#[tokio::test]
#[ignore = "needs a Vault server"]
async fn key_value_v1_read_succeeds() {
    let client = approle_client().await;

    let response = KeyValue::new(KeyValueVersion::One, "legacy")
        .read(&client, "hello")
        .await
        .expect("KV v1 read failed");

    assert_eq!(foo_bar(), response.data);
}

#[tokio::test]
#[ignore = "needs a Vault server"]
async fn key_value_v2_read_succeeds() {
    let client = approle_client().await;

    let response = KeyValue::new(KeyValueVersion::Two, "secret")
        .read(&client, "hello")
        .await
        .expect("KV v2 read failed");

    assert_eq!(foo_bar(), response.data);
}

#[tokio::test]
#[ignore = "needs a Vault server"]
async fn key_value_read_of_missing_secret_fails() {
    let client = approle_client().await;

    for (version, mount) in [
        (KeyValueVersion::One, "legacy"),
        (KeyValueVersion::Two, "secret"),
    ] {
        let response = KeyValue::new(version, mount)
            .read(&client, "does-not-exist")
            .await;
        assert!(response.is_err(), "{mount}: {response:?}");
    }
}

#[tokio::test]
#[ignore = "needs a Vault server"]
async fn key_value_read_with_invalid_token_fails() {
    set_up().await;
    let client = AuthenticatedVaultClient::new(Box::new(vault_client()), "not-a-token".into());

    for (version, mount) in [
        (KeyValueVersion::One, "legacy"),
        (KeyValueVersion::Two, "secret"),
    ] {
        let response = KeyValue::new(version, mount).read(&client, "hello").await;
        assert!(response.is_err(), "{mount}: {response:?}");
    }
}

#[tokio::test]
#[ignore = "needs a Vault server"]
async fn health_succeeds() {
    let response = health(&vault_client()).await.expect("health failed");

    assert!(response.initialized);
    assert!(!response.sealed);
    assert!(!response.standby);
    assert!(!response.cluster_id.is_empty());
    assert_eq!(common::pinned_vault_version(), response.version);
}

#[tokio::test]
#[ignore = "needs a Vault server"]
async fn leader_succeeds() {
    let response = leader(&vault_client()).await.expect("leader failed");

    // The dev server is a single node without high availability.
    assert!(!response.ha_enabled);
    assert!(!response.performance_standby);
}
