use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::domain::user::User;

#[derive(Debug, Serialize)]
pub struct MeResponse {
    pub id: Uuid,
    pub auth_user_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<User> for MeResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            auth_user_id: user.auth_user_id,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}
