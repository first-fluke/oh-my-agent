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
