# aptly-publishing-gateway

## Overview

Rust workspace for an Aptly publishing gateway. The `api` crate is an HTTP server that accepts package uploads and (in
future) publishes them to an Aptly repository. The `cli` crate is a standalone client for uploading packages from CI
pipelines or local machines.

## Conventions

Always load the following skills:

- `conventions-rust`

### Workspace Dependencies

- Declare all shared deps in root `Cargo.toml` `[workspace.dependencies]`.
- Crates use `dep.workspace = true`; no local version pins.

### Config

- clap always parses all flags and env vars.
- Infra concerns (bind address, etc.) are always in clap, never in TOML (`--config-file`).
- API keys live in TOML (`--config-file`).
- The Dockerfile defaults `APTLY_PUBLISH_CONFIG` to `/config/config.toml`.

### Auth

- Bearer token in `Authorization` header.
- Per-key `scope` is a shell-style glob (`globset`) matched against the
  `X-Distribution` request header.
- `/health` is unauthenticated. All other routes are authed.

## Verification

```bash
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps
```

Use the `docker-compose.yaml` for manual testing and smoke tests as needed, using the CLI as a testing harness.

```bash
cargo run -p cli -- publish --file pkg.deb --distibution trixie --url http://localhost:8080 --key test-key-change-me
```

## Notes

- Extensive clippy lint config in root `Cargo.toml`.
- The `cli` crate does not depend on the `api` crate. The two are independent - the contract is the HTTP API, not shared
  types.
- CI builds `cli` for Linux (cross). `api` ships only via Docker image (ghcr.io/silvenga/aptly-publishing-gateway).
