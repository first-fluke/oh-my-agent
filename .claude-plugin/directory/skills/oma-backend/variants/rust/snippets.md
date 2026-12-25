# Backend Agent - Code Snippets (Rust / Axum)

Copy-paste ready patterns. Use these as starting points, adapt to the specific task. Every file starts with a comment that names its path.

---

## 1. Axum Handler with Auth Middleware

```rust
// src/handlers/resource.rs
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    AppState,
    error::AppError,
    extractors::auth::AuthUser,
    models::resource::{
        PaginatedResponse, PaginationParams, Resource, ResourceCreate, ResourceUpdate,
    },
};

/// GET /api/resources?page=1&size=20
pub async fn list_resources(
    State(state): State<AppState>,
    user: AuthUser,
    Query(params): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Resource>>, AppError> {
    let result = state
        .resource_service
        .list(&state.db, user.id, &params)
        .await?;
    Ok(Json(result))
}

/// GET /api/resources/{id}
pub async fn get_resource(
    State(state): State<AppState>,
    user: AuthUser,
    Path(resource_id): Path<Uuid>,
) -> Result<Json<Resource>, AppError> {
    // The service owns the ownership check and returns NotFound/Forbidden.
    let resource = state
        .resource_service
        .get_for_user(&state.db, resource_id, user.id)
        .await?;
    Ok(Json(resource))
}

/// POST /api/resources
pub async fn create_resource(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<ResourceCreate>,
) -> Result<(StatusCode, Json<Resource>), AppError> {
    let resource = state
        .resource_service
        .create(&state.db, user.id, payload)
        .await?;
    Ok((StatusCode::CREATED, Json(resource)))
}

/// PATCH /api/resources/{id}
pub async fn update_resource(
    State(state): State<AppState>,
    user: AuthUser,
    Path(resource_id): Path<Uuid>,
    Json(payload): Json<ResourceUpdate>,
) -> Result<Json<Resource>, AppError> {
    let resource = state
        .resource_service
        .update(&state.db, resource_id, user.id, payload)
        .await?;
    Ok(Json(resource))
}

/// DELETE /api/resources/{id}
pub async fn delete_resource(
    State(state): State<AppState>,
    user: AuthUser,
    Path(resource_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    state
        .resource_service
        .delete(&state.db, resource_id, user.id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// src/extractors/auth.rs
use axum::{extract::FromRequestParts, http::request::Parts};
use jsonwebtoken::{Validation, decode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{AppState, error::AppError};

/// The claims of an access token. `decode` checks `exp`.
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub exp: i64,
}

/// Authenticated user injected by the JWT extractor.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: Uuid,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;

        let token_data = decode::<Claims>(token, &state.jwt_decoding_key, &Validation::default())
            .map_err(|_| AppError::Unauthorized)?;

        Ok(AuthUser {
            id: token_data.claims.sub,
        })
    }
}
```

Rate limit for the sign-in route (`tower_governor` 0.8): `auth_router` in section 4. Behind a proxy that sets `X-Forwarded-For` use `SmartIpKeyExtractor`, or all clients share one limit.

---

## 2. Serde + Validator Struct

```rust
// src/models/resource.rs
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// Represents a row in the `resources` table.
#[derive(Debug, Clone, Serialize)]
pub struct Resource {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub user_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request body for POST /api/resources
#[derive(Debug, Deserialize, Validate)]
pub struct ResourceCreate {
    #[validate(length(min = 1, max = 200, message = "title must be 1-200 characters"))]
    pub title: String,

    #[validate(length(max = 2000, message = "description must not exceed 2000 characters"))]
    pub description: Option<String>,
}

/// Request body for PATCH /api/resources/{id}
#[derive(Debug, Deserialize, Validate)]
pub struct ResourceUpdate {
    #[validate(length(min = 1, max = 200, message = "title must be 1-200 characters"))]
    pub title: Option<String>,

    /// `None` means "do not change"; `Some(None)` means "set to null"
    #[serde(default, with = "serde_with::rust::double_option")]
    #[validate(length(max = 2000, message = "description must not exceed 2000 characters"))]
    pub description: Option<Option<String>>,
}

/// Paginated list query params
#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    #[serde(default = "default_page")]
    pub page: i64,
    #[serde(default = "default_size")]
    pub size: i64,
}

fn default_page() -> i64 {
    1
}

fn default_size() -> i64 {
    20
}

/// Generic paginated response envelope
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub size: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_description_distinguishes_missing_null_and_value() {
        let missing: ResourceUpdate = serde_json::from_str(r#"{}"#).unwrap();
        let cleared: ResourceUpdate = serde_json::from_str(r#"{"description":null}"#).unwrap();
        let value: ResourceUpdate = serde_json::from_str(r#"{"description":"new"}"#).unwrap();
        assert_eq!(missing.description, None);
        assert_eq!(cleared.description, Some(None));
        assert_eq!(value.description, Some(Some("new".to_owned())));
    }
}
```

---

## 3. SQLx Query Example (Compile-Time Checked)

```rust
// src/repositories/resource.rs
use sqlx::PgPool;
use uuid::Uuid;

use crate::{error::AppError, models::resource::Resource};

// `query_as!` checks the SQL against the database in DATABASE_URL at compile time
pub struct ResourceRepository;

impl ResourceRepository {
    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Resource>, AppError> {
        let row = sqlx::query_as!(
            Resource,
            r#"
            SELECT id, title, description, user_id, created_at, updated_at
            FROM resources
            WHERE id = $1
              AND deleted_at IS NULL
            "#,
            id
        )
        .fetch_optional(pool)
        .await?;

        Ok(row)
    }

    pub async fn find_all_by_user(
        pool: &PgPool,
        user_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Resource>, i64), AppError> {
        // Run count and data queries concurrently
        let (rows, total) = tokio::try_join!(
            sqlx::query_as!(
                Resource,
                r#"
                SELECT id, title, description, user_id, created_at, updated_at
                FROM resources
                WHERE user_id = $1
                  AND deleted_at IS NULL
                ORDER BY created_at DESC, id DESC
                LIMIT $2 OFFSET $3
                "#,
                user_id,
                limit,
                offset,
            )
            .fetch_all(pool),
            sqlx::query_scalar!(
                "SELECT COUNT(*) FROM resources WHERE user_id = $1 AND deleted_at IS NULL",
                user_id
            )
            .fetch_one(pool),
        )?;

        Ok((rows, total.unwrap_or(0)))
    }

    pub async fn insert(
        pool: &PgPool,
        user_id: Uuid,
        title: &str,
        description: Option<&str>,
    ) -> Result<Resource, AppError> {
        let row = sqlx::query_as!(
            Resource,
            r#"
            INSERT INTO resources (title, description, user_id)
            VALUES ($1, $2, $3)
            RETURNING id, title, description, user_id, created_at, updated_at
            "#,
            title,
            description,
            user_id,
        )
        .fetch_one(pool)
        .await?;

        Ok(row)
    }

    pub async fn update(
        pool: &PgPool,
        id: Uuid,
        title: Option<&str>,
        description: Option<Option<&str>>,
    ) -> Result<Resource, AppError> {
        // Build a targeted update; only changed fields are written
        let row = sqlx::query_as!(
            Resource,
            r#"
            UPDATE resources
            SET title       = COALESCE($2, title),
                description = CASE WHEN $3 THEN $4 ELSE description END
            WHERE id = $1
              AND deleted_at IS NULL
            RETURNING id, title, description, user_id, created_at, updated_at
            "#,
            id,
            title,
            description.is_some(), // $3: whether to touch the column
            description.flatten(), // $4: the new value (may be NULL)
        )
        .fetch_optional(pool)
        .await?
        .ok_or(AppError::NotFound)?;

        Ok(row)
    }

    pub async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query!(
            "UPDATE resources SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL",
            id
        )
        .execute(pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound);
        }

        Ok(())
    }
}
```

---

## 4. Axum State-Based Dependency Injection

```rust
// src/lib.rs
pub mod error;
pub mod extractors;
pub mod handlers;
pub mod models;
pub mod repositories;
pub mod services;

use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    routing::{get, post},
};
use jsonwebtoken::{DecodingKey, EncodingKey};
use sqlx::PgPool;
use tower_governor::{GovernorLayer, governor::GovernorConfigBuilder};

use crate::{
    handlers::{auth, resource},
    services::{ResourceService, UserService},
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub resource_service: Arc<ResourceService>,
    pub user_service: Arc<UserService>,
    pub jwt_encoding_key: Arc<EncodingKey>,
    pub jwt_decoding_key: Arc<DecodingKey>,
}

impl AppState {
    pub fn new(db: PgPool, jwt_secret: &[u8]) -> jsonwebtoken::errors::Result<Self> {
        Ok(Self {
            db,
            resource_service: Arc::new(ResourceService),
            user_service: Arc::new(UserService),
            jwt_encoding_key: Arc::new(EncodingKey::from_secret(jwt_secret)?),
            jwt_decoding_key: Arc::new(DecodingKey::from_secret(jwt_secret)?),
        })
    }
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route(
            "/api/resources",
            get(resource::list_resources).post(resource::create_resource),
        )
        .route(
            "/api/resources/{id}",
            get(resource::get_resource)
                .patch(resource::update_resource)
                .delete(resource::delete_resource),
        )
        .merge(auth_router())
        .with_state(state)
}

fn auth_router() -> Router<AppState> {
    let login_limit = GovernorConfigBuilder::default()
        .per_second(12) // one attempt comes back every 12 seconds
        .burst_size(5) // five attempts at once for one client address
        .finish()
        .expect("both values are above zero");

    // Without this the table of addresses only grows
    let limiter = login_limit.limiter().clone();
    tokio::spawn(async move {
        let mut timer = tokio::time::interval(Duration::from_secs(60));
        loop {
            timer.tick().await;
            limiter.retain_recent();
        }
    });

    Router::new()
        .route("/api/auth/login", post(auth::login))
        .layer(GovernorLayer::new(login_limit))
}

// src/main.rs
use std::net::SocketAddr;

use anyhow::Context;
use backend::{AppState, create_router};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let jwt_secret = std::env::var("JWT_SECRET").context("JWT_SECRET")?;
    anyhow::ensure!(
        jwt_secret.len() >= 32,
        "JWT_SECRET must contain at least 32 bytes"
    );
    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL")?;
    let pool = sqlx::PgPool::connect(&database_url).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    let app = create_router(AppState::new(pool, jwt_secret.as_bytes())?);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;

    tracing::info!("listening on {}", listener.local_addr()?);
    // The limit for the sign-in reads the client address from the connection
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
```

---

## 5. Repository Pattern with SQLx

The repository is in section 3. Its service:

```rust
// src/services/resource.rs
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::{
    error::AppError,
    models::resource::{
        PaginatedResponse, PaginationParams, Resource, ResourceCreate, ResourceUpdate,
    },
    repositories::resource::ResourceRepository,
};

pub struct ResourceService;

impl ResourceService {
    pub async fn list(
        &self,
        pool: &PgPool,
        user_id: Uuid,
        params: &PaginationParams,
    ) -> Result<PaginatedResponse<Resource>, AppError> {
        let size = params.size.clamp(1, 100);
        let page = params.page.max(1);
        let offset = (page - 1).saturating_mul(size);

        let (items, total) =
            ResourceRepository::find_all_by_user(pool, user_id, size, offset).await?;

        Ok(PaginatedResponse {
            items,
            total,
            page,
            size,
        })
    }

    pub async fn get_for_user(
        &self,
        pool: &PgPool,
        resource_id: Uuid,
        user_id: Uuid,
    ) -> Result<Resource, AppError> {
        let resource = ResourceRepository::find_by_id(pool, resource_id)
            .await?
            .ok_or(AppError::NotFound)?;

        if resource.user_id != user_id {
            return Err(AppError::Forbidden);
        }

        Ok(resource)
    }

    pub async fn create(
        &self,
        pool: &PgPool,
        user_id: Uuid,
        payload: ResourceCreate,
    ) -> Result<Resource, AppError> {
        payload
            .validate()
            .map_err(|e| AppError::Validation(e.to_string()))?;

        ResourceRepository::insert(
            pool,
            user_id,
            &payload.title,
            payload.description.as_deref(),
        )
        .await
    }

    pub async fn update(
        &self,
        pool: &PgPool,
        resource_id: Uuid,
        user_id: Uuid,
        payload: ResourceUpdate,
    ) -> Result<Resource, AppError> {
        payload
            .validate()
            .map_err(|e| AppError::Validation(e.to_string()))?;

        // Confirm ownership before mutating
        self.get_for_user(pool, resource_id, user_id).await?;

        ResourceRepository::update(
            pool,
            resource_id,
            payload.title.as_deref(),
            payload.description.as_ref().map(|opt| opt.as_deref()),
        )
        .await
    }

    pub async fn delete(
        &self,
        pool: &PgPool,
        resource_id: Uuid,
        user_id: Uuid,
    ) -> Result<(), AppError> {
        self.get_for_user(pool, resource_id, user_id).await?;
        ResourceRepository::soft_delete(pool, resource_id).await
    }
}
```

---

## 6. Paginated Query

`find_all_by_user` in section 3 and `list` in section 5.

---

## 7. SQLx Migration

```sql
-- migrations/20240101000001_create_resources.sql
CREATE TABLE resources (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    title       VARCHAR(200) NOT NULL,
    description TEXT,
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at  TIMESTAMPTZ
);

CREATE INDEX idx_resources_user_id ON resources(user_id);
CREATE INDEX idx_resources_created_at ON resources(created_at DESC);

-- Trigger to auto-update updated_at
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER resources_set_updated_at
    BEFORE UPDATE ON resources
    FOR EACH ROW
    EXECUTE FUNCTION set_updated_at();
```

Run migrations via:

```bash
sqlx migrate run
```

---

## 8. Integration Test with axum::test

```rust
// tests/api/main.rs
// `#[sqlx::test]` gives every test an empty database of its own with the migrations
// applied. It needs PostgreSQL, and DATABASE_URL with a user who may create databases.
mod auth;
mod common;
mod resources;
mod rules;

// tests/api/common.rs
use std::net::SocketAddr;

use axum::{
    Router,
    body::{Body, to_bytes},
    extract::ConnectInfo,
    http::{Method, Request, StatusCode, header},
};
use backend::{AppState, create_router, extractors::auth::Claims};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt; // for `oneshot`
use uuid::Uuid;

const JWT_SECRET: &[u8] = b"test-only-jwt-key-with-at-least-32-bytes";

pub fn app(pool: &PgPool) -> Router {
    create_router(AppState::new(pool.clone(), JWT_SECRET).unwrap())
}

pub async fn create_user(pool: &PgPool, email: &str, password_hash: &str) -> Uuid {
    sqlx::query_scalar!(
        "INSERT INTO users (email, password) VALUES ($1, $2) RETURNING id",
        email,
        password_hash,
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

/// The access token of a new user.
pub async fn sign_in(pool: &PgPool) -> String {
    let email = format!("{}@example.com", Uuid::new_v4());
    let claims = Claims {
        sub: create_user(pool, &email, "unused").await,
        exp: (Utc::now() + Duration::minutes(5)).timestamp(),
    };
    let key = EncodingKey::from_secret(JWT_SECRET).unwrap();
    encode(&Header::default(), &claims, &key).unwrap()
}

pub async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .extension(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 1234))))
        .body(body.map_or_else(Body::empty, |json| Body::from(json.to_string())))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

// tests/api/resources.rs
use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{app, send, sign_in};

#[sqlx::test]
async fn create_resource_returns_201(pool: PgPool) {
    let app = app(&pool);
    let token = sign_in(&pool).await;

    let (status, body) = send(
        &app,
        Method::POST,
        "/api/resources",
        &token,
        Some(json!({ "title": "Test Resource", "description": "Integration test" })),
    )
    .await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["title"], "Test Resource");
    assert!(body["id"].is_string());
}

#[sqlx::test]
async fn get_unknown_resource_returns_404(pool: PgPool) {
    let app = app(&pool);
    let token = sign_in(&pool).await;
    let uri = format!("/api/resources/{}", Uuid::new_v4());

    let (status, _) = send(&app, Method::GET, &uri, &token, None).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}
```
