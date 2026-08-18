# aptly-publishing-gateway

An HTTP gateway for publishing packages to an [Aptly](https://www.aptly.info/) repository. Accepts package uploads via an authenticated HTTP API and (in future) publishes them to a configured Aptly repository.

## Components

- **api** - The HTTP server. Accepts package uploads, authenticates Bearer tokens against a configured key list, and scopes each key to a distribution glob pattern.
- **cli** - A standalone CLI client for uploading packages from CI pipelines or local machines.

The two crates are independent. The `cli` does not depend on the `api` crate. The contract between them is the HTTP API, not shared types.

## Configuration

The server reads configuration from either a TOML file or CLI flags and environment variables. The two modes are mutually exclusive.

### TOML Mode

```bash
aptly-publish-api --config-file config.toml
```

See [`config.example.toml`](config.example.toml) for the schema. The TOML file is the sole source of truth - CLI flags (other than `--config-file`) are ignored.

### Flag Mode

```bash
aptly-publish-api --bind 0.0.0.0:8080 --api-key secret
```

CLI flags and environment variables are managed by clap. Precedence: flag > env var > hardcoded default.

| Flag / Env Var | Description | Default |
|----------------|-------------|---------|
| `--config-file` / `APTLY_PUBLISH_CONFIG` | Path to TOML config file | *none* |
| `--bind` / `APTLY_PUBLISH_BIND` | Bind address | `127.0.0.1:8080` |
| `--api-key` / `APTLY_PUBLISH_API_KEY` | API key (repeatable, comma-separated in env) | *none* |

## API

- `GET /health` - Unauthenticated. Returns `200 ok`.
- `POST /publish` - Authenticated. Requires `Authorization: Bearer <key>` and `X-Distribution: <name>` headers. Currently returns `501 Not Implemented`.

## Building

```bash
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --no-deps
```