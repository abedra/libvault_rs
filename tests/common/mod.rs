//! Shared by the tests that run against a real Vault.

const COMPOSE: &str = include_str!("../../docker/docker-compose.yml");

/// The Vault version pinned in `docker/docker-compose.yml`. Fails if the
/// services there do not all use the same one.
pub fn pinned_vault_version() -> &'static str {
    let mut versions = COMPOSE
        .lines()
        .filter_map(|line| line.trim().strip_prefix("image: hashicorp/vault:"));
    let version = versions.next().expect("no Vault image in compose file");
    assert!(
        versions.all(|other| other == version),
        "the compose services use different Vault versions"
    );
    version
}
