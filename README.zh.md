# Rust Axum Starter

<!-- README-I18N:START -->

[English](./README.md) | **汉语**

<!-- README-I18N:END -->

一个精简的 Rust Web API 脚手架，可自由搭配 `react-starter` 或 `vue-starter`。它与 `go-fiber-starter` 实现相同的健康检查、注册、登录、用户资料、错误和 OpenAPI 规则。

## 主要特性

- Rust 1.97.1 与 edition 2024
- axum 0.8 与 Tokio
- SQLx 0.9、SQLite 和迁移
- Argon2 密码哈希与 HS256 JWT 认证
- code-first OpenAPI 3.1 与 Swagger UI
- 不强制依赖环境变量的分层 YAML 配置
- 强类型 Problem 错误和契约 HTTP 测试
- 严格 Clippy 检查并禁止 unsafe 代码
- Alpine 多阶段生产镜像

## 快速开始

通过 mise 安装锁定的稳定 Rust 工具链：

```bash
mise install
mise exec -- cargo run
```

默认监听 `http://127.0.0.1:25610`。

- 健康检查：`http://127.0.0.1:25610/api/health`
- Swagger UI：`http://127.0.0.1:25610/docs/`
- OpenAPI JSON：`http://127.0.0.1:25610/openapi.json`
- OpenAPI YAML：`http://127.0.0.1:25610/openapi.yaml`

## 配置

提交到仓库的默认值位于 `config/config.yaml`。将 `config/config.local.yaml.example` 复制为 `config/config.local.yaml`，即可覆盖本机端口、密钥或数据库路径。本地配置最后加载，并已被 Git 忽略。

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

应用会在绑定 HTTP 端口前验证配置。

## 共同 API

| 方法 | 路径 | 认证 |
| --- | --- | --- |
| `GET` | `/api/health` | 否 |
| `POST` | `/api/auth/register` | 否 |
| `POST` | `/api/auth/login` | 否 |
| `GET` | `/api/auth/profile` | Bearer JWT |

精确字段、状态码和错误语义见 [`CONTRACT.md`](CONTRACT.md)。

## 检查命令

```bash
mise exec -- cargo fmt --all -- --check
mise exec -- cargo clippy --all-targets --all-features -- -D warnings
mise exec -- cargo test
mise exec -- cargo build --release --locked
```

测试覆盖 YAML 覆盖规则、健康检查、OpenAPI 3.1、输入校验、缺失认证、重复注册和完整的注册—登录—资料流程。

## Docker

```bash
docker build -t rust-axum-starter .
docker run --rm -p 25610:25610 rust-axum-starter
```

发布镜像时，请使用挂载的 `config/config.local.yaml` 替换仓库中的开发 JWT 密钥。

## 项目结构

```text
rust-axum-starter/
├── config/                 # 默认配置与本地配置示例
├── migrations/             # 嵌入二进制的 SQLx 迁移
├── src/
│   ├── auth.rs             # 密码与 JWT 操作
│   ├── config.rs           # 分层 YAML 加载与校验
│   ├── db.rs               # SQLite 连接池与迁移
│   ├── error.rs            # 共同 Problem 错误
│   ├── routes.rs           # 强类型路由和 OpenAPI 声明
│   └── state.rs            # 应用共享状态
└── tests/                  # 契约与配置测试
```

## 依赖策略

依赖以 2026-07-29 可用的最新稳定版为目标。Argon2 使用 `0.5.3`，因为更新的 `0.6` 仍处于 RC 阶段；本脚手架明确不使用预发布依赖。

