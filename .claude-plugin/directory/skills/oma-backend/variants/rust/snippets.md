# Backend Agent - Code Snippets (Rust / Axum)

Copy-paste ready patterns. Use these as starting points, adapt to the specific task. Every file starts with a comment that names its path. The files of the endpoint are in `api-template.rs`; the sections only name them.

---

## 1. Axum Handler with Auth Middleware

In `api-template.rs`:

- `// src/handlers/resource.rs`: five routes, HTTP concerns only
- `// src/extractors/auth.rs`: `AuthUser` from the token

Rate limit for the sign-in route (`tower_governor` 0.8): `auth_router` in section 4. Behind a proxy that sets `X-Forwarded-For` use `SmartIpKeyExtractor`, or all clients share one limit.

---

## 2. Serde + Validator Struct

In `api-template.rs`:

- `// src/models/resource.rs`: `Option<Option<String>>` separates "do not change" from "set to null"

---

## 3. SQLx Query Example (Compile-Time Checked)

In `api-template.rs`:

- `// src/repositories/resource.rs`: `query_as!` checks the SQL against the database in `DATABASE_URL`

---

## 4. Axum State-Based Dependency Injection

In `api-template.rs`:

- `// src/lib.rs`: `AppState`, the routes, and `auth_router` with its limit
- `// src/main.rs`

---

## 5. Repository Pattern with SQLx

In `api-template.rs`, on top of the repository in section 3:

- `// src/services/resource.rs`: validation and ownership checks

---

## 6. Paginated Query

In `api-template.rs`: `find_all_by_user` of the repository and `list` of the service.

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
