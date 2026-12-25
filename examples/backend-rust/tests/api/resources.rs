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
