use crate::auth::{generate_session_token, get_session_expiry, hash_password, verify_password};
use crate::models::*;
use crate::dto::*;
use crate::repositories::{UserRepository, SessionRepository, RoleRepository, PermissionRepository};
use crate::errors::AppError;
use std::sync::Arc;

pub struct AuthService {
    user_repo: Arc<UserRepository>,
    session_repo: Arc<SessionRepository>,
    role_repo: Arc<RoleRepository>,
    permission_repo: Arc<PermissionRepository>,
}

impl AuthService {
    pub fn new(
        user_repo: Arc<UserRepository>,
        session_repo: Arc<SessionRepository>,
        role_repo: Arc<RoleRepository>,
        permission_repo: Arc<PermissionRepository>,
    ) -> Self {
        Self {
            user_repo,
            session_repo,
            role_repo,
            permission_repo,
        }
    }

    pub async fn register(&self, payload: RegisterRequest) -> Result<AuthResponse, AppError> {
        if self.user_repo.get_by_username(&payload.username).await.is_ok() {
            return Err(AppError::UserAlreadyExists);
        }

        let password_hash = hash_password(&payload.password)
            .map_err(|_| AppError::PasswordHashError)?;

        let user = self.user_repo.create(&payload.username, &payload.email, &password_hash).await?;

        // Assign default role
        let role_user = self.role_repo.get_by_name("user").await?;
        self.role_repo.assign_to_user(&user.id, &role_user.id).await?;

        let token = generate_session_token();
        let expires_at = get_session_expiry();

        self.session_repo.create(&user.id, &token, &expires_at).await?;

        let roles = self.role_repo.get_user_roles(&user.id).await.unwrap_or_default();
        let permissions = self.permission_repo.get_user_permissions(&user.id).await.unwrap_or_default();

        let user_with_roles = UserWithRoles {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
            roles,
            permissions,
        };

        Ok(AuthResponse {
            token,
            user: user_with_roles,
        })
    }

    pub async fn login(&self, payload: LoginRequest) -> Result<AuthResponse, AppError> {
        let user = self.user_repo.get_by_username(&payload.username)
            .await
            .map_err(|_| AppError::InvalidCredentials)?;

        verify_password(&payload.password, &user.password_hash)
            .map_err(|_| AppError::PasswordHashError)?
            .then_some(())
            .ok_or(AppError::InvalidCredentials)?;

        let token = generate_session_token();
        let expires_at = get_session_expiry();

        self.session_repo.create(&user.id, &token, &expires_at).await?;

        let roles = self.role_repo.get_user_roles(&user.id).await.unwrap_or_default();
        let permissions = self.permission_repo.get_user_permissions(&user.id).await.unwrap_or_default();

        let user_with_roles = UserWithRoles {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
            roles,
            permissions,
        };

        Ok(AuthResponse {
            token,
            user: user_with_roles,
        })
    }

    pub async fn logout(&self, user_id: &str) -> Result<(), AppError> {
        self.session_repo.delete_by_user_id(user_id).await?;
        Ok(())
    }

    pub async fn validate_session(&self, token: &str) -> Result<AuthUser, AppError> {
        let session = self.session_repo.get_by_token(token).await
            .map_err(|_| AppError::Unauthorized)?;

        let user = self.user_repo.get_by_id(&session.user_id).await
            .map_err(|_| AppError::Unauthorized)?;

        let roles = self.role_repo.get_user_roles(&user.id)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|r| r.name)
            .collect();

        let permissions = self.permission_repo.get_user_permissions(&user.id)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|p| p.name)
            .collect();

        Ok(AuthUser {
            id: user.id,
            username: user.username,
            email: user.email,
            roles,
            permissions,
        })
    }
}
