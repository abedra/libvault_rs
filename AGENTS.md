# libvault_rs agent guidelines

## Project context

A Rust library (crate `libvault_rs`, edition 2021) for HashiCorp Vault. Endpoints
are implemented as needed; the README has tables of what is supported.

- `src/client/` - `VaultClient` trait, HTTP client and errors
- `src/auth/approle/` - AppRole login
- `src/secrets/key_value/` - Key/Value V1 and V2
- `src/sys/` - `/sys/health` and `/sys/leader`
- `examples/` - `key_value.rs`, `sys.rs`, a Vault policy and setup notes
- `docker/docker-compose.yml` - local Vault server for the examples

## Build and checks

CI (`.github/workflows/tests.yml`) runs on pushes and pull requests to `master`:

- `cargo build --verbose`
- `cargo test --verbose`

Unit tests sit next to the code and use stub clients and JSON fixtures
(`test_helpers.rs`).

## Pitfalls

- `cargo publish` releases the crate to crates.io. Do not run it unless asked.
- The examples connect to `localhost:8200` over plain HTTP, and the setup in
  `examples/README.md` changes that Vault server (auth methods, policies, mounts,
  secrets). Use only a disposable server.
- `examples/README.md` says `cargo run --example main`, but the examples present
  are `key_value` and `sys`.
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
