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
