# Rust Axum Starter

<!-- README-I18N:START -->

**English** | [汉语](./README.zh.md)

<!-- README-I18N:END -->

A compact Rust web API starter that can be paired with either `react-starter` or `vue-starter`. It implements the same health, registration, login, profile, error, and OpenAPI rules as `go-fiber-starter`.

## Features

- Rust 1.97.1 and edition 2024
- axum 0.8 and Tokio
- SQLx 0.9 with SQLite migrations
- Argon2 password hashing and HS256 JWT authentication
- Code-first OpenAPI 3.1 with Swagger UI
- Layered YAML configuration without mandatory environment variables
- Typed problem responses and contract-focused HTTP tests
- Strict Clippy checks and forbidden unsafe code
- Multi-stage Alpine production image

## Quick start

Install the pinned stable Rust toolchain with mise:

```bash
mise install
mise exec -- cargo run
```

The server listens on `http://127.0.0.1:25610` by default.

- Health: `http://127.0.0.1:25610/api/health`
- Swagger UI: `http://127.0.0.1:25610/docs/`
- OpenAPI JSON: `http://127.0.0.1:25610/openapi.json`
- OpenAPI YAML: `http://127.0.0.1:25610/openapi.yaml`

## Configuration

The committed defaults live in `config/config.yaml`. Copy `config/config.local.yaml.example` to `config/config.local.yaml` for machine-specific ports, secrets, or database paths. The local file is loaded last and is ignored by Git.

```yaml
app:
  host: "127.0.0.1"
  port: 25610
  environment: "development"
jwt:
  secret: "replace-this-secret-before-production"
  expiration: 604800
database:
  path: "data/db.sqlite"
logging:
  filter: "rust_axum_starter=info,tower_http=info"
```

Configuration is validated before binding the HTTP listener.

## Shared API

| Method | Path | Authentication |
| --- | --- | --- |
| `GET` | `/api/health` | No |
| `POST` | `/api/auth/register` | No |
| `POST` | `/api/auth/login` | No |
| `GET` | `/api/auth/profile` | Bearer JWT |

See [`CONTRACT.md`](CONTRACT.md) for exact fields, statuses, and error semantics.

## Checks

```bash
mise exec -- cargo fmt --all -- --check
mise exec -- cargo clippy --all-targets --all-features -- -D warnings
mise exec -- cargo test
mise exec -- cargo build --release --locked
```

The tests cover YAML overrides, health, OpenAPI 3.1, validation errors, missing authentication, duplicate registration, and the complete register-login-profile flow.

## Docker

```bash
docker build -t rust-axum-starter .
docker run --rm -p 25610:25610 rust-axum-starter
```

When publishing the image, replace the committed development JWT secret with a mounted `config/config.local.yaml`.

## Project layout

```text
rust-axum-starter/
├── config/                 # Default and local YAML examples
├── migrations/             # Embedded SQLx migrations
├── src/
│   ├── auth.rs             # Password and JWT operations
│   ├── config.rs           # Layered YAML loading and validation
│   ├── db.rs               # SQLite pool and migrations
│   ├── error.rs            # Shared problem responses
│   ├── routes.rs           # Typed routes and OpenAPI declarations
│   └── state.rs            # Shared application state
└── tests/                  # Contract and configuration tests
```

## Dependency policy

Dependencies target the latest stable releases available on 2026-07-29. Argon2 uses `0.5.3` because the newer `0.6` line is still release-candidate software; the starter intentionally avoids pre-release dependencies.

