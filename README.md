# Rust Axum Starter

[![Rust](https://img.shields.io/badge/Rust-1.97-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Axum](https://img.shields.io/badge/Axum-0.8-6f42c1)](https://github.com/tokio-rs/axum)
[![SQLx](https://img.shields.io/badge/SQLx-0.9-1f6feb)](https://github.com/launchbadge/sqlx)
[![OpenAPI](https://img.shields.io/badge/OpenAPI-3.1-6BA539?logo=openapiinitiative&logoColor=white)](./CONTRACT.md)

<!-- README-I18N:START -->

**English** | [汉语](./README.zh.md)

<!-- README-I18N:END -->

A production-minded Rust web API starter built with Axum, SQLx, SQLite, JWT, and code-first OpenAPI.

> [!NOTE]
> This backend follows the same [HTTP contract](./CONTRACT.md) as `go-fiber-starter`. Pair it with either `react-starter` or `vue-starter` without changing application-level API behavior.

## Overview

The starter keeps transport, authentication, persistence, configuration, and API documentation explicit. Utoipa generates the OpenAPI document from Rust code, while integration tests protect the shared response and error shapes expected by both frontend starters.

## Highlights

- Rust 1.97.1 with the 2024 edition and `unsafe` code forbidden
- Axum 0.8 and Tokio for the HTTP runtime
- SQLx 0.9 with SQLite and embedded migrations
- Argon2 password hashing and JWT authentication
- Code-first OpenAPI 3.1 plus Swagger UI
- YAML configuration with an ignored local override
- Typed Problem responses covered by integration tests
- Matching macOS/Linux shell scripts and Windows batch scripts
- Multi-stage Docker image build

## Tech stack

| Area | Choice |
| --- | --- |
| HTTP | Axum 0.8, Tokio, Tower HTTP |
| Data | SQLx 0.9, SQLite |
| Authentication | Argon2, JSON Web Tokens |
| API documentation | Utoipa, Swagger UI, OpenAPI 3.1 |
| Configuration | YAML, Serde |
| Validation and errors | Validator, Problem Details |
| Toolchain | Rust 1.97.1, Cargo, mise |

## Quick start

### Prerequisites

- [mise](https://mise.jdx.dev/) or a compatible Rust 1.97.1 toolchain
- A POSIX shell on macOS/Linux, or Command Prompt on Windows

### macOS or Linux

```bash
mise install
./scripts/run.sh
```

### Windows

```bat
mise install
scripts\run.bat
```

The API listens at `http://127.0.0.1:31000` by default.

| Resource | URL |
| --- | --- |
| Health check | `http://127.0.0.1:31000/api/health` |
| Swagger UI | `http://127.0.0.1:31000/docs/` |
| OpenAPI JSON | `http://127.0.0.1:31000/openapi.json` |
| OpenAPI YAML | `http://127.0.0.1:31000/openapi.yaml` |

## Shared API contract

Both frontend starters consume the same endpoints and response shapes:

| Method | Path | Authentication | Purpose |
| --- | --- | --- | --- |
| `GET` | `/api/health` | No | Service health |
| `POST` | `/api/auth/register` | No | Create an account |
| `POST` | `/api/auth/login` | No | Obtain a bearer token |
| `GET` | `/api/auth/profile` | Bearer JWT | Read the signed-in profile |

See [CONTRACT.md](./CONTRACT.md) for schemas, validation rules, error responses, and compatibility requirements.

## Configuration

Create a local override before using the starter outside a disposable development environment:

```bash
cp config/config.local.yaml.example config/config.local.yaml
```

The committed defaults are equivalent to:

```yaml
app:
  host: "127.0.0.1"
  port: 31000
  environment: "development"

database:
  path: "data/db.sqlite"

jwt:
  secret: "replace-this-secret-before-production"
  expiration: 604800

logging:
  filter: "rust_axum_starter=info,tower_http=info"
```

> [!WARNING]
> The checked-in JWT value is for local development only. Keep real secrets in the ignored `config/config.local.yaml` file or inject an equivalent deployment-specific configuration.

## Pair with a frontend

Disable the frontend mock adapter and point its Vite proxy at this service:

```dotenv
VITE_USE_MOCK=false
VITE_PROXY_HOST=http://127.0.0.1:31000
```

Save those values in the frontend's `.env.development.local`, then start either frontend normally. The Vue starter uses port `30000` by default; the React starter can use the same backend target from its own local override.

## Cross-platform scripts

| Task | macOS/Linux | Windows | Result |
| --- | --- | --- | --- |
| Start | `./scripts/run.sh` | `scripts\run.bat` | Run the development API |
| Test | `./scripts/test.sh` | `scripts\test.bat` | Format check, lint, and tests |
| Build | `./scripts/build.sh` | `scripts\build.bat` | Release binaries in `target/release/` |
| Docker | `./scripts/docker-build.sh` | `scripts\docker-build.bat` | Build a local container image |

## Docker

Build the image with the cross-platform helper:

```bash
./scripts/docker-build.sh rust-axum-starter:local
```

For a container, set the listener to all interfaces in `config/config.local.yaml` and replace the development secret:

```yaml
app:
  host: "0.0.0.0"
  port: 31000

jwt:
  secret: "replace-with-a-long-random-secret"
```

Mount that ignored file when starting the container on macOS/Linux:

```bash
docker run --rm \
  --mount type=bind,source="$(pwd)/config/config.local.yaml",target=/app/config/config.local.yaml,readonly \
  -p 31000:31000 \
  rust-axum-starter:local
```

> [!IMPORTANT]
> The current `Dockerfile` declares port `25610`, while `config/config.yaml` listens on `31000`. The explicit `-p 31000:31000` mapping above matches the running service. Align the image metadata and runtime configuration before relying on automatic port discovery in an orchestrator.

On Windows, use the same `--mount` target with an absolute host path accepted by Docker Desktop.

## Project structure

```text
rust-axum-starter/
├── config/          # YAML defaults and local override example
├── migrations/      # SQLx database migrations
├── scripts/         # macOS/Linux and Windows workflows
├── src/             # HTTP, domain, persistence, and OpenAPI code
├── tests/           # Contract and integration tests
├── Cargo.toml       # Rust dependencies and project metadata
├── Dockerfile       # Multi-stage container build
└── CONTRACT.md      # Shared frontend/backend HTTP contract
```

## Quality checks

Run the same checks used by the project scripts:

```bash
./scripts/test.sh
./scripts/build.sh
```

On Windows:

```bat
scripts\test.bat
scripts\build.bat
```

## Compatibility notes

- `argon2` remains on the latest stable `0.5.x` line because `0.6` is still a release candidate.
- Keep [CONTRACT.md](./CONTRACT.md) synchronized with the other three starters whenever an endpoint or schema changes.
- Treat Docker image construction as a separate verification step on a machine with Docker available.

## Troubleshooting

### The server rejects the configuration

Check YAML indentation and value types, then compare your local override with `config/config.local.yaml.example`. Port values must be integers and required secret fields must not be empty.

### Port `31000` is already in use

Stop the conflicting process or change `app.port` in `config/config.local.yaml`. Update `VITE_PROXY_HOST` in the paired frontend to match.

### SQLx cannot open the database

Ensure the process can create and write to the configured `data/` directory, and keep `mode=rwc` in the SQLite URL when the database file does not exist yet.
