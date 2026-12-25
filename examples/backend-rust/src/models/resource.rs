use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// Represents a row in the `resources` table.
#[derive(Debug, Clone, Serialize)]
pub struct Resource {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub user_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request body for POST /api/resources
#[derive(Debug, Deserialize, Validate)]
pub struct ResourceCreate {
    #[validate(length(min = 1, max = 200, message = "title must be 1-200 characters"))]
    pub title: String,

    #[validate(length(max = 2000, message = "description must not exceed 2000 characters"))]
    pub description: Option<String>,
}

/// Request body for PATCH /api/resources/{id}
#[derive(Debug, Deserialize, Validate)]
pub struct ResourceUpdate {
    #[validate(length(min = 1, max = 200, message = "title must be 1-200 characters"))]
    pub title: Option<String>,

    /// `None` means "do not change"; `Some(None)` means "set to null"
    #[serde(default, with = "serde_with::rust::double_option")]
    #[validate(length(max = 2000, message = "description must not exceed 2000 characters"))]
    pub description: Option<Option<String>>,
}

/// Paginated list query params
#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    #[serde(default = "default_page")]
    pub page: i64,
    #[serde(default = "default_size")]
    pub size: i64,
}

fn default_page() -> i64 {
    1
}

fn default_size() -> i64 {
    20
}

/// Generic paginated response envelope
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub size: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_description_distinguishes_missing_null_and_value() {
        let missing: ResourceUpdate = serde_json::from_str(r#"{}"#).unwrap();
        let cleared: ResourceUpdate = serde_json::from_str(r#"{"description":null}"#).unwrap();
        let value: ResourceUpdate = serde_json::from_str(r#"{"description":"new"}"#).unwrap();
        assert_eq!(missing.description, None);
        assert_eq!(cleared.description, Some(None));
        assert_eq!(value.description, Some(Some("new".to_owned())));
    }
}
