use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The columns of `users` that the sign-in needs. It must never reach a client.
pub struct Credentials {
    pub id: Uuid,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub access_token: String,
}
