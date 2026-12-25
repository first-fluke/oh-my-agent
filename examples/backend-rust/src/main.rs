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
