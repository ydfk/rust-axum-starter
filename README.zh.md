# Rust Axum Starter

[![Rust](https://img.shields.io/badge/Rust-1.97-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Axum](https://img.shields.io/badge/Axum-0.8-6f42c1)](https://github.com/tokio-rs/axum)
[![SQLx](https://img.shields.io/badge/SQLx-0.9-1f6feb)](https://github.com/launchbadge/sqlx)
[![OpenAPI](https://img.shields.io/badge/OpenAPI-3.1-6BA539?logo=openapiinitiative&logoColor=white)](./CONTRACT.md)

<!-- README-I18N:START -->

[English](./README.md) | **汉语**

<!-- README-I18N:END -->

一个面向生产实践的 Rust Web API 脚手架，基于 Axum、SQLx、SQLite、JWT 和代码优先的 OpenAPI 构建。

> [!NOTE]
> 该后端与 `go-fiber-starter` 遵循同一份 [HTTP 契约](./CONTRACT.md)。它可以和 `react-starter` 或 `vue-starter` 任意组合，不需要改变应用层 API 行为。

## 项目概览

该脚手架明确划分传输、认证、持久化、配置和 API 文档。Utoipa 根据 Rust 代码生成 OpenAPI 文档，集成测试则保护两个前端脚手架依赖的共享响应和错误结构。

## 主要特性

- Rust 1.97.1、2024 edition，并禁止 `unsafe` 代码
- 使用 Axum 0.8 和 Tokio 提供 HTTP 运行时
- 使用 SQLx 0.9、SQLite 和内嵌迁移
- 使用 Argon2 哈希密码并通过 JWT 认证
- 代码优先的 OpenAPI 3.1 和 Swagger UI
- YAML 配置及被 Git 忽略的本地覆盖文件
- 由集成测试覆盖的类型化 Problem 响应
- 配套的 macOS/Linux Shell 脚本和 Windows 批处理脚本
- 多阶段 Docker 镜像构建

## 技术栈

| 领域 | 选型 |
| --- | --- |
| HTTP | Axum 0.8、Tokio、Tower HTTP |
| 数据 | SQLx 0.9、SQLite |
| 认证 | Argon2、JSON Web Tokens |
| API 文档 | Utoipa、Swagger UI、OpenAPI 3.1 |
| 配置 | YAML、Serde |
| 校验与错误 | Validator、Problem Details |
| 工具链 | Rust 1.97.1、Cargo、mise |

## 快速开始

### 前置要求

- [mise](https://mise.jdx.dev/) 或兼容的 Rust 1.97.1 工具链
- macOS/Linux 使用 POSIX Shell，Windows 使用命令提示符

### macOS 或 Linux

```bash
mise install
./scripts/run.sh
```

### Windows

```bat
mise install
scripts\run.bat
```

API 默认监听 `http://127.0.0.1:31000`。

| 资源 | 地址 |
| --- | --- |
| 健康检查 | `http://127.0.0.1:31000/api/health` |
| Swagger UI | `http://127.0.0.1:31000/docs/` |
| OpenAPI JSON | `http://127.0.0.1:31000/openapi.json` |
| OpenAPI YAML | `http://127.0.0.1:31000/openapi.yaml` |

## 共享 API 契约

两个前端脚手架使用相同的端点和响应结构：

| 方法 | 路径 | 认证 | 用途 |
| --- | --- | --- | --- |
| `GET` | `/api/health` | 否 | 服务健康状态 |
| `POST` | `/api/auth/register` | 否 | 创建账户 |
| `POST` | `/api/auth/login` | 否 | 获取 Bearer Token |
| `GET` | `/api/auth/profile` | Bearer JWT | 读取当前登录用户资料 |

数据结构、校验规则、错误响应和兼容要求见 [CONTRACT.md](./CONTRACT.md)。

## 配置

在一次性开发环境之外使用前，请创建本地覆盖文件：

```bash
cp config/config.local.yaml.example config/config.local.yaml
```

仓库中的默认配置等价于：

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
> 仓库中的 JWT 值仅用于本地开发。真实密钥应保存在被忽略的 `config/config.local.yaml` 中，或通过等效的部署专属配置注入。

## 与前端组合

关闭前端 Mock 适配器，并将 Vite 代理指向本服务：

```dotenv
VITE_USE_MOCK=false
VITE_PROXY_HOST=http://127.0.0.1:31000
```

将这些值保存到前端的 `.env.development.local`，再正常启动任一前端。Vue 脚手架默认使用端口 `30000`；React 脚手架也可以在自己的本地覆盖文件中使用同一后端目标。

## 跨平台脚本

| 任务 | macOS/Linux | Windows | 结果 |
| --- | --- | --- | --- |
| 启动 | `./scripts/run.sh` | `scripts\run.bat` | 运行开发 API |
| 测试 | `./scripts/test.sh` | `scripts\test.bat` | 格式检查、Lint 和测试 |
| 构建 | `./scripts/build.sh` | `scripts\build.bat` | 在 `target/release/` 生成发布二进制文件 |
| Docker | `./scripts/docker-build.sh` | `scripts\docker-build.bat` | 构建本地容器镜像 |

## Docker

使用跨平台辅助脚本构建镜像：

```bash
./scripts/docker-build.sh rust-axum-starter:local
```

在容器中运行时，请在 `config/config.local.yaml` 中让服务监听所有接口，并替换开发密钥：

```yaml
app:
  host: "0.0.0.0"
  port: 31000

jwt:
  secret: "replace-with-a-long-random-secret"
```

在 macOS/Linux 启动容器时挂载这个被忽略的文件：

```bash
docker run --rm \
  --mount type=bind,source="$(pwd)/config/config.local.yaml",target=/app/config/config.local.yaml,readonly \
  -p 31000:31000 \
  rust-axum-starter:local
```

> [!IMPORTANT]
> 当前 `Dockerfile` 声明端口 `25610`，而 `config/config.yaml` 监听 `31000`。上面的显式 `-p 31000:31000` 映射与实际服务一致。在编排平台中依赖自动端口发现之前，请统一镜像元数据和运行配置。

Windows 使用相同的 `--mount` 目标，并把宿主机路径换成 Docker Desktop 接受的绝对路径。

## 项目结构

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

## 质量检查

运行项目脚本使用的同一套检查：

```bash
./scripts/test.sh
./scripts/build.sh
```

Windows 上运行：

```bat
scripts\test.bat
scripts\build.bat
```

## 兼容性说明

- `argon2` 保持在最新稳定的 `0.5.x` 系列，因为 `0.6` 仍是候选版本。
- 修改端点或数据结构时，请保持 [CONTRACT.md](./CONTRACT.md) 与另外三个脚手架同步。
- Docker 镜像构建应在装有 Docker 的机器上作为独立验证步骤执行。

## 故障排查

### 服务拒绝配置

检查 YAML 缩进和值类型，再将本地覆盖文件与 `config/config.local.yaml.example` 对比。端口值必须是整数，必填密钥字段不能为空。

### 端口 `31000` 已被占用

停止冲突进程，或修改 `config/config.local.yaml` 中的 `app.port`。同时更新配套前端中的 `VITE_PROXY_HOST`。

### SQLx 无法打开数据库

确保进程能够创建并写入配置的 `data/` 目录；如果数据库文件尚不存在，请在 SQLite URL 中保留 `mode=rwc`。
