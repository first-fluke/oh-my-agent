use axum::{
    Router,
    http::{Method, StatusCode},
};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::common::{app, send, sign_in};

/// The address of a new resource.
async fn create(app: &Router, token: &str, body: Value) -> String {
    let (status, body) = send(app, Method::POST, "/api/resources", token, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);
    format!("/api/resources/{}", body["id"].as_str().unwrap())
}

#[sqlx::test]
async fn update_changes_only_the_fields_that_were_sent(pool: PgPool) {
    let app = app(&pool);
    let token = sign_in(&pool).await;
    let old = json!({ "title": "Old", "description": "Stays" });
    let uri = create(&app, &token, old).await;

    let new_title = Some(json!({ "title": "New" }));
    let (_, renamed) = send(&app, Method::PATCH, &uri, &token, new_title).await;
    let no_description = Some(json!({ "description": null }));
    let (_, cleared) = send(&app, Method::PATCH, &uri, &token, no_description).await;

    assert_eq!(
        (&renamed["title"], &renamed["description"]),
        (&json!("New"), &json!("Stays"))
    );
    assert_eq!(
        (&cleared["title"], &cleared["description"]),
        (&json!("New"), &Value::Null)
    );
}

#[sqlx::test]
async fn list_has_each_resource_once(pool: PgPool) {
    let app = app(&pool);
    let token = sign_in(&pool).await;
    for number in 0..9 {
        create(&app, &token, json!({ "title": format!("Report {number}") })).await;
    }
    // Rows with the same time have no order of their own
    sqlx::query!("UPDATE resources SET created_at = NOW()")
        .execute(&pool)
        .await
        .unwrap();

    let mut titles = Vec::new();
    for page in [1, 2, 3, 4, 5, i64::MAX] {
        let uri = format!("/api/resources?page={page}&size=2");
        let (_, body) = send(&app, Method::GET, &uri, &token, None).await;
        assert_eq!(body["total"], 9);
        for item in body["items"].as_array().unwrap() {
            titles.push(item["title"].as_str().unwrap().to_owned());
        }
    }

    titles.sort();
    let all: Vec<_> = (0..9).map(|number| format!("Report {number}")).collect();
    assert_eq!(titles, all);
}

#[sqlx::test]
async fn only_the_owner_sees_a_resource_until_it_is_deleted(pool: PgPool) {
    let app = app(&pool);
    let owner = sign_in(&pool).await;
    let other = sign_in(&pool).await;
    let uri = create(&app, &owner, json!({ "title": "Mine" })).await;
    for method in [Method::GET, Method::DELETE] {
        let (status, _) = send(&app, method, &uri, &other, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    let (status, _) = send(&app, Method::DELETE, &uri, &owner, None).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(&app, Method::GET, &uri, &owner, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let rows = sqlx::query_scalar!("SELECT COUNT(*) FROM resources")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, Some(1));
}

#[sqlx::test]
async fn invalid_input_returns_422(pool: PgPool) {
    let app = app(&pool);
    let token = sign_in(&pool).await;
    let no_title = Some(json!({ "title": "" }));

    let (status, body) = send(&app, Method::POST, "/api/resources", &token, no_title).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body["error"].as_str().unwrap().contains("1-200 characters"));
}
