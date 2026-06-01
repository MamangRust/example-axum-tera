use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateRoleForm {
    pub name: String,
    pub description: Option<String>,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateRoleForm {
    pub name: String,
    pub description: Option<String>,
    pub csrf_token: String,
}

#[derive(Debug, Serialize)]
pub struct RoleResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub user_count: Option<i64>,
}
