use crate::models::*;
use crate::dto::*;
use crate::repositories::RoleRepository;
use crate::errors::AppError;
use std::sync::Arc;

pub struct RoleService {
    role_repo: Arc<RoleRepository>,
}

impl RoleService {
    pub fn new(role_repo: Arc<RoleRepository>) -> Self {
        Self { role_repo }
    }

    pub async fn get_all_roles(&self) -> Result<Vec<RoleResponse>, AppError> {
        let roles = self.role_repo.get_all().await?;
        let mut responses = Vec::new();

        for role in roles {
            let user_count = self.role_repo.get_user_count(&role.id).await?;
            responses.push(RoleResponse {
                id: role.id,
                name: role.name,
                description: role.description,
                created_at: role.created_at,
                user_count: Some(user_count),
            });
        }

        Ok(responses)
    }

    pub async fn create_role(&self, payload: CreateRoleForm) -> Result<Role, AppError> {
        let role = self.role_repo.create(&payload.name, payload.description.as_deref()).await?;
        Ok(role)
    }

    pub async fn update_role(&self, id: &str, payload: UpdateRoleForm) -> Result<Role, AppError> {
        let role = self.role_repo.update(id, &payload.name, payload.description.as_deref()).await?;
        Ok(role)
    }

    pub async fn delete_role(&self, id: &str) -> Result<(), AppError> {
        self.role_repo.delete(id).await?;
        Ok(())
    }

    pub async fn get_role(&self, id: &str) -> Result<RoleResponse, AppError> {
        let r = self.role_repo.get_by_id(id).await.map_err(|e| {
            if matches!(e, sqlx::Error::RowNotFound) {
                AppError::NotFound
            } else {
                AppError::DatabaseError(e)
            }
        })?;

        let user_count = self.role_repo.get_user_count(&r.id).await.map_err(AppError::DatabaseError)?;

        Ok(RoleResponse {
            id: r.id,
            name: r.name,
            description: r.description,
            created_at: r.created_at,
            user_count: Some(user_count),
        })
    }
}
