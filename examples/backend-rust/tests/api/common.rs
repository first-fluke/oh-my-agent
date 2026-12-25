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
