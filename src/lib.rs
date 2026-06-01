pub mod auth;
pub mod config;
pub mod dto;
pub mod errors;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod repositories;
pub mod services;
pub mod tera_helpers;

use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use axum_csrf::{CsrfConfig, CsrfLayer, Key};

pub use crate::tera_helpers::TeraTemplate;
pub use crate::config::Config;
pub use crate::repositories::{UserRepository, SessionRepository, RoleRepository, PermissionRepository};
pub use crate::services::{AuthService, UserService, RoleService, PermissionService};

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub tera: Arc<TeraTemplate>,
    pub auth_service: Arc<AuthService>,
    pub user_service: Arc<UserService>,
    pub role_service: Arc<RoleService>,
    pub permission_service: Arc<PermissionService>,
}

pub fn create_router(app_state: AppState) -> Router {
    let html_routes = Router::new()
        .route("/", get(handlers::index))
        .route("/login", get(handlers::login_page))
        .route("/login", post(handlers::login_submit))
        .route("/register", get(handlers::register_page))
        .route("/register", post(handlers::register_submit))
        .route("/logout", get(handlers::logout_page))
        .route("/admin/users", get(handlers::admin_users_page))
        .route("/admin/users/create", get(handlers::create_user_page))
        .route("/admin/users/create", post(handlers::create_user_submit))
        .route("/admin/users/:user_id/edit", get(handlers::edit_user_page))
        .route(
            "/admin/users/:user_id/edit",
            post(handlers::edit_user_submit),
        )
        .route(
            "/admin/users/:user_id/delete",
            post(handlers::delete_user_submit),
        )
        .route("/admin/users/export", get(handlers::export_users_csv))
        .route("/admin/users/import", post(handlers::import_users_csv))
        .route("/admin/roles", get(handlers::admin_roles_page))
        .route("/admin/roles/create", get(handlers::create_role_page))
        .route("/admin/roles/create", post(handlers::create_role_submit))
        .route("/admin/roles/:role_id/edit", get(handlers::edit_role_page))
        .route(
            "/admin/roles/:role_id/edit",
            post(handlers::edit_role_submit),
        )
        .route(
            "/admin/roles/:role_id/delete",
            post(handlers::delete_role_submit),
        )
        .route("/admin/permissions", get(handlers::admin_permissions_page))
        .route("/admin/permissions/create", get(handlers::create_permission_page))
        .route("/admin/permissions/create", post(handlers::create_permission_submit))
        .route("/admin/permissions/:permission_id/edit", get(handlers::edit_permission_page))
        .route("/admin/permissions/:permission_id/edit", post(handlers::edit_permission_submit))
        .route("/admin/permissions/:permission_id/delete", post(handlers::delete_permission_submit))
        .layer(axum::middleware::from_fn_with_state(
            app_state.clone(),
            middleware::auth_middleware,
        ));

    let api_routes = Router::new()
        .route("/auth/register", post(handlers::register))
        .route("/auth/login", post(handlers::login))
        .route("/auth/logout", post(handlers::logout))
        .route("/auth/me", get(handlers::get_current_user))
        .route("/admin/users", get(handlers::admin_list_users))
        .route("/admin/permissions", get(handlers::admin_list_permissions))
        .route("/admin/users/:user_id/permissions", get(handlers::get_user_permissions))
        .route(
            "/admin/users/:user_id/permissions/:permission_id",
            axum::routing::delete(handlers::remove_permission_from_user_submit),
        )
        .route(
            "/admin/permissions/assign-to-user",
            post(handlers::assign_permission_to_user_submit),
        )
        .route(
            "/admin/roles/:role_id/permissions",
            get(handlers::get_role_permissions),
        )
        .route(
            "/admin/roles/:role_id/permissions/:permission_id",
            axum::routing::delete(handlers::remove_permission_from_role_submit),
        )
        .route(
            "/admin/permissions/assign-to-role",
            post(handlers::assign_permission_to_role_submit),
        )
        .route("/health", get(handlers::health_check));

    let csrf_secret = app_state.config.csrf_secret.as_bytes();
    let key = if csrf_secret.len() >= 64 {
        Key::from(&csrf_secret[..64])
    } else {
        let mut key_bytes = [0u8; 64];
        key_bytes[..csrf_secret.len()].copy_from_slice(csrf_secret);
        Key::from(&key_bytes)
    };

    let csrf_config = CsrfConfig::default()
        .with_key(Some(key));

    Router::new()
        .nest("/", html_routes)
        .nest("/api", api_routes)
        .with_state(app_state)
        .layer(CsrfLayer::new(csrf_config))
        .layer(TraceLayer::new_for_http())
}
