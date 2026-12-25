use axum::http::{Method, StatusCode};
use backend::services::hash_password;
use serde_json::json;
use sqlx::PgPool;

use crate::common::{app, create_user, send};

#[sqlx::test]
async fn login_takes_the_right_password_and_five_attempts(pool: PgPool) {
    let app = app(&pool);
    create_user(&pool, "ada@example.com", &hash_password("right").unwrap()).await;
    let attempt = |email: &'static str, password: &'static str| {
        let body = Some(json!({ "email": email, "password": password }));
        send(&app, Method::POST, "/api/auth/login", "", body)
    };

    let (status, body) = attempt("ada@example.com", "right").await;
    assert_eq!(status, StatusCode::OK);
    let token = body["access_token"].as_str().unwrap();
    let (status, _) = send(&app, Method::GET, "/api/resources", token, None).await;
    assert_eq!(status, StatusCode::OK);

    let (wrong_password, _) = attempt("ada@example.com", "wrong").await;
    assert_eq!(wrong_password, StatusCode::UNAUTHORIZED);
    let (unknown_address, _) = attempt("bob@example.com", "right").await;
    assert_eq!(unknown_address, StatusCode::UNAUTHORIZED);
    for _ in 0..2 {
        attempt("ada@example.com", "right").await;
    }
    let (sixth, _) = attempt("ada@example.com", "right").await;
    assert_eq!(sixth, StatusCode::TOO_MANY_REQUESTS);
}

#[sqlx::test]
async fn a_token_with_another_signature_returns_401(pool: PgPool) {
    let app = app(&pool);
    let token = "eyJhbGciOiJub25lIn0.eyJzdWIiOiIxIn0.";

    let (status, _) = send(&app, Method::GET, "/api/resources", token, None).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
