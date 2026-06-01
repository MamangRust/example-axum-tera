use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreatePermissionForm {
    pub name: String,
    pub description: Option<String>,
    pub csrf_token: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePermissionForm {
    pub name: String,
    pub description: Option<String>,
    pub csrf_token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PermissionResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct AssignPermissionToUserForm {
    pub user_id: String,
    pub permission_id: String,
}

#[derive(Debug, Deserialize)]
pub struct AssignPermissionToRoleForm {
    pub role_id: String,
    pub permission_id: String,
}
