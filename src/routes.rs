use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;
use uuid::Uuid;

use crate::{
    auth::{create_token, decode_subject, hash_password, verify_password},
    error::{AppError, Problem},
    model::{UserRecord, UserResponse},
    state::AppState,
};

#[derive(Debug, Deserialize, ToSchema)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TokenResponse {
    pub token: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
    pub version: &'static str,
}

#[derive(OpenApi)]
#[openapi(
    paths(health, register, login, profile),
    components(schemas(Credentials, TokenResponse, HealthResponse, UserResponse, Problem)),
    tags(
        (name = "system", description = "Service status"),
        (name = "auth", description = "User authentication")
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearerAuth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::Http::new(
                        utoipa::openapi::security::HttpAuthScheme::Bearer,
                    ),
                ),
            );
        }
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/profile", get(profile))
        .route("/openapi.yaml", get(openapi_yaml))
        .merge(SwaggerUi::new("/docs").url("/openapi.json", ApiDoc::openapi()))
        .with_state(state)
}

#[utoipa::path(
    get,
    path = "/api/health",
    tag = "system",
    responses((status = 200, description = "Service is healthy", body = HealthResponse))
)]
async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "rust-axum-starter",
        version: env!("CARGO_PKG_VERSION"),
    })
}

#[utoipa::path(
    post,
    path = "/api/auth/register",
    tag = "auth",
    request_body = Credentials,
    responses(
        (status = 201, description = "User created", body = UserResponse),
        (status = 409, description = "Username already exists", body = Problem),
        (status = 422, description = "Invalid credentials", body = Problem),
        (status = 500, description = "Internal error", body = Problem)
    )
)]
async fn register(
    State(state): State<AppState>,
    Json(credentials): Json<Credentials>,
) -> Result<(StatusCode, Json<UserResponse>), AppError> {
    validate_credentials(&credentials)?;
    let existing = sqlx::query("SELECT 1 FROM users WHERE username = ?")
        .bind(&credentials.username)
        .fetch_optional(&state.pool)
        .await
        .map_err(AppError::internal)?;
    if existing.is_some() {
        return Err(AppError::Conflict("用户名已存在".to_owned()));
    }

    let password_hash = hash_password(credentials.password).await?;
    let now = Utc::now();
    let user = UserRecord {
        id: Uuid::new_v4(),
        username: credentials.username,
        password_hash,
        created_at: now,
        updated_at: now,
    };
    sqlx::query(
        "INSERT INTO users (id, username, password_hash, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(user.id)
    .bind(&user.username)
    .bind(&user.password_hash)
    .bind(user.created_at)
    .bind(user.updated_at)
    .execute(&state.pool)
    .await
    .map_err(AppError::internal)?;

    Ok((StatusCode::CREATED, Json(user.into())))
}

#[utoipa::path(
    post,
    path = "/api/auth/login",
    tag = "auth",
    request_body = Credentials,
    responses(
        (status = 200, description = "Authenticated", body = TokenResponse),
        (status = 401, description = "Invalid username or password", body = Problem),
        (status = 422, description = "Invalid credentials", body = Problem),
        (status = 500, description = "Internal error", body = Problem)
    )
)]
async fn login(
    State(state): State<AppState>,
    Json(credentials): Json<Credentials>,
) -> Result<Json<TokenResponse>, AppError> {
    validate_credentials(&credentials)?;
    let user = find_user_by_username(&state, &credentials.username)
        .await?
        .ok_or_else(|| AppError::Unauthorized("用户名或密码错误".to_owned()))?;
    if !verify_password(credentials.password, user.password_hash.clone()).await? {
        return Err(AppError::Unauthorized("用户名或密码错误".to_owned()));
    }

    let token = create_token(&user.id.to_string(), &state.jwt)?;
    Ok(Json(TokenResponse { token }))
}

#[utoipa::path(
    get,
    path = "/api/auth/profile",
    tag = "auth",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, description = "Current user", body = UserResponse),
        (status = 401, description = "Missing or invalid token", body = Problem),
        (status = 404, description = "User no longer exists", body = Problem),
        (status = 500, description = "Internal error", body = Problem)
    )
)]
async fn profile(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserResponse>, AppError> {
    let token = bearer_token(&headers)?;
    let user_id = decode_subject(token, &state.jwt)?;
    let id =
        Uuid::parse_str(&user_id).map_err(|_| AppError::Unauthorized("认证信息无效".to_owned()))?;
    let user = find_user_by_id(&state, id)
        .await?
        .ok_or_else(|| AppError::NotFound("用户不存在".to_owned()))?;
    Ok(Json(user.into()))
}

async fn openapi_yaml() -> Result<String, AppError> {
    yaml_serde::to_string(&ApiDoc::openapi()).map_err(AppError::internal)
}

fn validate_credentials(credentials: &Credentials) -> Result<(), AppError> {
    let username_length = credentials.username.chars().count();
    let password_length = credentials.password.chars().count();
    if !(1..=64).contains(&username_length) {
        return Err(AppError::BadRequest(
            "用户名长度必须为 1 到 64 个字符".to_owned(),
        ));
    }
    if !(6..=72).contains(&password_length) {
        return Err(AppError::BadRequest(
            "密码长度必须为 6 到 72 个字符".to_owned(),
        ));
    }
    Ok(())
}

fn bearer_token(headers: &HeaderMap) -> Result<&str, AppError> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .filter(|token| !token.is_empty())
        .ok_or_else(|| AppError::Unauthorized("请提供 Bearer Token".to_owned()))
}

async fn find_user_by_username(
    state: &AppState,
    username: &str,
) -> Result<Option<UserRecord>, AppError> {
    sqlx::query_as!(
        UserRecord,
        r#"SELECT id AS "id: Uuid", username, password_hash, created_at AS "created_at: DateTime<Utc>", updated_at AS "updated_at: DateTime<Utc>" FROM users WHERE username = ?"#,
        username
    )
    .fetch_optional(&state.pool)
    .await
    .map_err(AppError::internal)
}

async fn find_user_by_id(state: &AppState, id: Uuid) -> Result<Option<UserRecord>, AppError> {
    sqlx::query_as!(
        UserRecord,
        r#"SELECT id AS "id: Uuid", username, password_hash, created_at AS "created_at: DateTime<Utc>", updated_at AS "updated_at: DateTime<Utc>" FROM users WHERE id = ?"#,
        id
    )
    .fetch_optional(&state.pool)
    .await
    .map_err(AppError::internal)
}
