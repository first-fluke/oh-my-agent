use sqlx::PgPool;

use crate::{error::AppError, models::user::Credentials};

pub struct UserRepository;

impl UserRepository {
    pub async fn find_by_email(
        pool: &PgPool,
        email: &str,
    ) -> Result<Option<Credentials>, AppError> {
        let row = sqlx::query_as!(
            Credentials,
            "SELECT id, password FROM users WHERE email = $1",
            email
        )
        .fetch_optional(pool)
        .await?;

        Ok(row)
    }
}
