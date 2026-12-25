use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    AppState,
    error::AppError,
    extractors::auth::AuthUser,
    models::resource::{
        PaginatedResponse, PaginationParams, Resource, ResourceCreate, ResourceUpdate,
    },
};

/// GET /api/resources?page=1&size=20
pub async fn list_resources(
    State(state): State<AppState>,
    user: AuthUser,
    Query(params): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Resource>>, AppError> {
    let result = state
        .resource_service
        .list(&state.db, user.id, &params)
        .await?;
    Ok(Json(result))
}

/// GET /api/resources/{id}
pub async fn get_resource(
    State(state): State<AppState>,
    user: AuthUser,
    Path(resource_id): Path<Uuid>,
) -> Result<Json<Resource>, AppError> {
    // The service owns the ownership check and returns NotFound/Forbidden.
    let resource = state
        .resource_service
        .get_for_user(&state.db, resource_id, user.id)
        .await?;
    Ok(Json(resource))
}

/// POST /api/resources
pub async fn create_resource(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<ResourceCreate>,
) -> Result<(StatusCode, Json<Resource>), AppError> {
    let resource = state
        .resource_service
        .create(&state.db, user.id, payload)
        .await?;
    Ok((StatusCode::CREATED, Json(resource)))
}

/// PATCH /api/resources/{id}
pub async fn update_resource(
    State(state): State<AppState>,
    user: AuthUser,
    Path(resource_id): Path<Uuid>,
    Json(payload): Json<ResourceUpdate>,
) -> Result<Json<Resource>, AppError> {
    let resource = state
        .resource_service
        .update(&state.db, resource_id, user.id, payload)
        .await?;
    Ok(Json(resource))
}

/// DELETE /api/resources/{id}
pub async fn delete_resource(
    State(state): State<AppState>,
    user: AuthUser,
    Path(resource_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    state
        .resource_service
        .delete(&state.db, resource_id, user.id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
