use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::{
    error::AppError,
    models::resource::{
        PaginatedResponse, PaginationParams, Resource, ResourceCreate, ResourceUpdate,
    },
    repositories::resource::ResourceRepository,
};

pub struct ResourceService;

impl ResourceService {
    pub async fn list(
        &self,
        pool: &PgPool,
        user_id: Uuid,
        params: &PaginationParams,
    ) -> Result<PaginatedResponse<Resource>, AppError> {
        let size = params.size.clamp(1, 100);
        let page = params.page.max(1);
        let offset = (page - 1).saturating_mul(size);

        let (items, total) =
            ResourceRepository::find_all_by_user(pool, user_id, size, offset).await?;

        Ok(PaginatedResponse {
            items,
            total,
            page,
            size,
        })
    }

    pub async fn get_for_user(
        &self,
        pool: &PgPool,
        resource_id: Uuid,
        user_id: Uuid,
    ) -> Result<Resource, AppError> {
        let resource = ResourceRepository::find_by_id(pool, resource_id)
            .await?
            .ok_or(AppError::NotFound)?;

        if resource.user_id != user_id {
            return Err(AppError::Forbidden);
        }

        Ok(resource)
    }

    pub async fn create(
        &self,
        pool: &PgPool,
        user_id: Uuid,
        payload: ResourceCreate,
    ) -> Result<Resource, AppError> {
        payload
            .validate()
            .map_err(|e| AppError::Validation(e.to_string()))?;

        ResourceRepository::insert(
            pool,
            user_id,
            &payload.title,
            payload.description.as_deref(),
        )
        .await
    }

    pub async fn update(
        &self,
        pool: &PgPool,
        resource_id: Uuid,
        user_id: Uuid,
        payload: ResourceUpdate,
    ) -> Result<Resource, AppError> {
        payload
            .validate()
            .map_err(|e| AppError::Validation(e.to_string()))?;

        // Confirm ownership before mutating
        self.get_for_user(pool, resource_id, user_id).await?;

        ResourceRepository::update(
            pool,
            resource_id,
            payload.title.as_deref(),
            payload.description.as_ref().map(|opt| opt.as_deref()),
        )
        .await
    }

    pub async fn delete(
        &self,
        pool: &PgPool,
        resource_id: Uuid,
        user_id: Uuid,
    ) -> Result<(), AppError> {
        self.get_for_user(pool, resource_id, user_id).await?;
        ResourceRepository::soft_delete(pool, resource_id).await
    }
}
