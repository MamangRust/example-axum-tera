use crate::models::*;
use crate::dto::*;
use crate::repositories::PermissionRepository;
use crate::errors::AppError;
use std::sync::Arc;

pub struct PermissionService {
    permission_repo: Arc<PermissionRepository>,
}

impl PermissionService {
    pub fn new(permission_repo: Arc<PermissionRepository>) -> Self {
        Self { permission_repo }
    }

    pub async fn get_all_permissions(&self) -> Result<Vec<PermissionResponse>, AppError> {
        let permissions = self.permission_repo.get_all().await?;
        let responses = permissions.into_iter().map(|p| PermissionResponse {
            id: p.id,
            name: p.name,
            description: p.description,
            created_at: p.created_at,
            updated_at: p.updated_at,
        }).collect();

        Ok(responses)
    }

    pub async fn create_permission(&self, payload: CreatePermissionForm) -> Result<Permission, AppError> {
        let permission = self.permission_repo.create(&payload.name, payload.description.as_deref()).await?;
        Ok(permission)
    }

    pub async fn update_permission(&self, id: &str, payload: UpdatePermissionForm) -> Result<Permission, AppError> {
        let permission = self.permission_repo.update(id, &payload.name, payload.description.as_deref()).await?;
        Ok(permission)
    }

    pub async fn delete_permission(&self, id: &str) -> Result<(), AppError> {
        self.permission_repo.delete(id).await?;
        Ok(())
    }

    pub async fn assign_to_user(&self, user_id: &str, permission_id: &str) -> Result<(), AppError> {
        self.permission_repo.assign_to_user(user_id, permission_id).await?;
        Ok(())
    }

    pub async fn remove_from_user(&self, user_id: &str, permission_id: &str) -> Result<(), AppError> {
        self.permission_repo.remove_from_user(user_id, permission_id).await?;
        Ok(())
    }

    pub async fn assign_to_role(&self, role_id: &str, permission_id: &str) -> Result<(), AppError> {
        self.permission_repo.assign_to_role(role_id, permission_id).await?;
        Ok(())
    }

    pub async fn remove_from_role(&self, role_id: &str, permission_id: &str) -> Result<(), AppError> {
        self.permission_repo.remove_from_role(role_id, permission_id).await?;
        Ok(())
    }

    pub async fn get_user_permissions(&self, user_id: &str) -> Result<Vec<Permission>, AppError> {
        let permissions = self.permission_repo.get_user_permissions(user_id).await?;
        Ok(permissions)
    }

    pub async fn get_role_permissions(&self, role_id: &str) -> Result<Vec<Permission>, AppError> {
        let permissions = self.permission_repo.get_role_permissions(role_id).await?;
        Ok(permissions)
    }

    pub async fn get_permission(&self, id: &str) -> Result<PermissionResponse, AppError> {
        let p = self.permission_repo.get_by_id(id).await.map_err(|e| {
            if matches!(e, sqlx::Error::RowNotFound) {
                AppError::NotFound
            } else {
                AppError::DatabaseError(e)
            }
        })?;

        Ok(PermissionResponse {
            id: p.id,
            name: p.name,
            description: p.description,
            created_at: p.created_at,
            updated_at: p.updated_at,
        })
    }

    pub async fn get_role_count(&self, id: &str) -> Result<i64, AppError> {
        let count = self.permission_repo.get_role_count_for_permission(id).await.map_err(AppError::DatabaseError)?;
        Ok(count)
    }
}
