use crate::errors::AppError;
use crate::models::*;
use crate::dto::*;
use crate::repositories::{UserRepository, RoleRepository};
use std::sync::Arc;

pub struct UserService {
    user_repo: Arc<UserRepository>,
    role_repo: Arc<RoleRepository>,
}

impl UserService {
    pub fn new(user_repo: Arc<UserRepository>, role_repo: Arc<RoleRepository>) -> Self {
        Self { user_repo, role_repo }
    }

    pub async fn get_all_users(&self) -> Result<Vec<UserResponse>, AppError> {
        let users = self.user_repo.get_all().await?;
        let mut responses = Vec::new();

        for user in users {
            let roles = self.role_repo.get_user_roles(&user.id)
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|r| r.name)
                .collect();

            responses.push(UserResponse {
                id: user.id,
                username: user.username,
                email: user.email,
                created_at: user.created_at,
                roles,
            });
        }

        Ok(responses)
    }

    pub async fn get_user_by_id(&self, id: &str) -> Result<UserResponse, AppError> {
        let user = self.user_repo.get_by_id(id).await?;
        let roles = self.role_repo.get_user_roles(&user.id)
            .await
            .unwrap()
            .into_iter()
            .map(|r| r.name)
            .collect();

        Ok(UserResponse {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
            roles,
        })
    }

    pub async fn create_user(&self, payload: CreateUserForm) -> Result<User, AppError> {
        // Logic similar to register but for admin
        let user = self.user_repo.create(&payload.username, &payload.email, &payload.password).await?;
        Ok(user)
    }

    pub async fn update_user(&self, id: &str, payload: UpdateUserForm) -> Result<User, AppError> {
        let user = self.user_repo.update(id, &payload.username, &payload.email).await?;
        Ok(user)
    }

    pub async fn delete_user(&self, id: &str) -> Result<(), AppError> {
        self.user_repo.delete(id).await?;
        Ok(())
    }

    pub async fn assign_role(&self, user_id: &str, role_id: &str) -> Result<(), AppError> {
        self.role_repo.assign_to_user(user_id, role_id).await?;
        Ok(())
    }
}
