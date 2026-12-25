use std::sync::LazyLock;

use anyhow::Context;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier},
};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use sqlx::PgPool;

use crate::{
    error::AppError, extractors::auth::Claims, models::user::LoginRequest,
    repositories::user::UserRepository,
};

/// Checked for an unknown address, so that the answer takes as long as for a known one.
static NO_PASSWORD: LazyLock<String> =
    LazyLock::new(|| hash_password("no user has this password").expect("a valid password"));

pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

fn is_password(password: &str, hash: &str) -> bool {
    Argon2::default()
        .verify_password(password.as_bytes(), hash)
        .is_ok()
}

pub struct UserService;

impl UserService {
    /// Returns an access token.
    pub async fn login(
        &self,
        pool: &PgPool,
        key: &EncodingKey,
        LoginRequest { email, password }: LoginRequest,
    ) -> Result<String, AppError> {
        let user = UserRepository::find_by_email(pool, &email).await?;

        // Argon2 needs a lot of time on purpose: not on a thread that serves requests
        let id = tokio::task::spawn_blocking(move || {
            let hash = user.as_ref().map_or(&*NO_PASSWORD, |user| &user.password);
            let valid = is_password(&password, hash);
            user.filter(|_| valid).map(|user| user.id)
        })
        .await
        .context("password check")?
        .ok_or(AppError::Unauthorized)?;

        let claims = Claims {
            sub: id,
            exp: (Utc::now() + Duration::minutes(15)).timestamp(),
        };
        Ok(encode(&Header::default(), &claims, key).context("access token")?)
    }
}
