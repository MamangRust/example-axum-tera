use serde::{Deserialize, Serialize};
use crate::models::role::Role;
use crate::models::permission::Permission;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserWithRoles {
    pub id: String,
    pub username: String,
    pub email: String,
    pub created_at: String,
    pub roles: Vec<Role>,
    pub permissions: Vec<Permission>,
}
