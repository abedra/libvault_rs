# libvault_rs agent guidelines

## Project context

A Rust library (crate `libvault_rs`, edition 2024, minimum Rust 1.85) for
HashiCorp Vault. Endpoints are implemented as needed; the README has tables of
what is supported.

- `src/client/` - `VaultClient` trait, HTTP client and errors
- `src/auth/approle/` - AppRole login
- `src/secrets/key_value/` - Key/Value V1 and V2
- `src/sys/` - `/sys/health` and `/sys/leader`
- `tests/` - tests against a real Vault server
- `examples/` - `key_value.rs`, `sys.rs`, a Vault policy and setup notes
- `docker/docker-compose.yml` - local Vault servers for the examples and tests

## Build and checks

CI (`.github/workflows/tests.yml`) runs on pushes and pull requests to `master`,
and other workflows can call it. Its jobs:

- `lint`: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`
- `test`: `cargo build --all-targets` and `cargo test` on stable Rust, with
  `RUSTFLAGS="-D warnings"`
- `msrv`: the same two commands on the `rust-version` in `Cargo.toml`, without
  `-D warnings`
- `integration`: the tests against a real Vault, with the commands below. Change
  the workflow and this file together.
- `package`: `cargo publish --dry-run`, which publishes nothing

Dependabot (`.github/dependabot.yml`) proposes weekly updates to the crates, the
GitHub Actions and the Vault image.

Unit tests sit next to the code and use stub clients and JSON fixtures
(`test_helpers.rs`).

### Tests against a real Vault

`tests/vault.rs` (HTTP) and `tests/vault_tls.rs` (TLS) need running servers, so
all their tests are `#[ignore]` and plain `cargo test` skips them. Any new test
there must be `#[ignore]` too. They need Docker with Compose and change the
server, so use only the disposable ones below. Run from the repository root.

HTTP tests, against `localhost:8200`:

```sh
docker compose -f docker/docker-compose.yml up -d --wait
cargo test --test vault -- --ignored
```

TLS tests, against a dev-TLS server on `localhost:8201`. The server generates a
new CA on every start, so copy it again after a restart:

```sh
docker compose -f docker/docker-compose.yml --profile tls up -d --wait vault-server-tls
mkdir -p target
docker compose -f docker/docker-compose.yml --profile tls cp vault-server-tls:/tmp/vault-ca.pem target/vault-ca.pem
cargo test --test vault_tls --no-run
SSL_CERT_FILE="$PWD/target/vault-ca.pem" cargo test --test vault_tls -- --ignored --exact health_succeeds_when_ca_is_trusted
cargo test --test vault_tls -- --ignored --exact health_fails_when_ca_is_not_trusted
```

The two TLS tests need opposite trust settings, so always run them separately as
above. Build first: `SSL_CERT_FILE` also applies to Cargo, which could not then
download crates. `--exact` runs nothing, and still succeeds, if a name is
misspelled.

Stop and remove both servers:

```sh
docker compose -f docker/docker-compose.yml --profile tls down
```

## Pitfalls

- Releases go through `.github/workflows/release.yml`, triggered by pushing a
  `vX.Y.Z` tag (see `RELEASING.md`). Agents must not push tags or publish:
  never run `cargo publish` without `--dry-run`.
- The examples connect to `localhost:8200` over plain HTTP, and the setup in
  `examples/README.md` changes that Vault server (auth methods, policies, mounts,
  secrets). Use only a disposable server.
- `Cargo.lock` is ignored by Git.

## Maintaining agent instructions

This file is the shared repository guidance. Keep tool-specific instruction
files focused on loading or referring to these guidelines so that assistants
receive consistent instructions.

The full set of AI rules files is:

- `AGENTS.md`
- `CLAUDE.md`
- `GEMINI.md`
- `.github/copilot-instructions.md`
- `.amazonq/rules/project.md`
- `.aider.conf.yml`

Whenever asked to add or update AI rules files, cover the full set.
