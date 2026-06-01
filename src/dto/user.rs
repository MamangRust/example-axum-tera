use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub username: String,
    pub email: String,
    pub created_at: String,
    pub roles: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserForm {
    pub username: String,
    pub email: String,
    pub password: String,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserForm {
    pub username: String,
    pub email: String,
    pub csrf_token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserCsvRecord {
    pub id: String,
    pub username: String,
    pub email: String,
    pub created_at: String,
}
