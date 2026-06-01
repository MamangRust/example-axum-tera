use crate::{
    errors::AppError,
    models::*,
    dto::*,
    AppState,
};
use axum::{
    extract::{State, Path},
    response::{Html},
    Form, Json,
};
use axum::extract::Extension;
use axum::http::{HeaderMap, StatusCode};

pub async fn admin_permissions_page(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Extension(auth_user): Extension<Option<AuthUser>>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;
    let permissions = state.permission_service.get_all_permissions().await?;
    
    if !auth_user.permissions.contains(&"permissions:read".to_string()) && !auth_user.roles.contains(&"admin".to_string()) {
        return Err(AppError::PermissionDenied);
    }
    
    let mut ctx = tera::Context::new();
    let current_user = UserResponse {
        id: auth_user.id.clone(),
        username: auth_user.username.clone(),
        email: auth_user.email.clone(),
        created_at: "".to_string(),
        roles: auth_user.roles.clone(),
    };
    let admin = auth_user.roles.contains(&"admin".to_string());
    ctx.insert("user", &current_user);
    ctx.insert("admin", &admin);
    ctx.insert("permissions", &permissions);
    ctx.insert("user_permissions", &auth_user.permissions);

    ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);
    let rendered = state.tera.render("admin/permissions/permissions.html", &ctx).map_err(|_| AppError::TemplateError)?;
    Ok((token, rendered))
}

pub async fn create_permission_submit(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Form(payload): Form<CreatePermissionForm>,
) -> Result<(axum_csrf::CsrfToken, (HeaderMap, Html<String>)), AppError> {
    token.verify(&payload.csrf_token).map_err(|_| AppError::InvalidCsrfToken)?;
    state.permission_service.create_permission(payload).await?;
    Ok((token, (HeaderMap::new(), Html(r#"<!DOCTYPE html><html><head><title>Permission Created</title><meta http-equiv="refresh" content="0;url=/admin/permissions" /></head><body><p>Permission created successfully! Redirecting...</p></body></html>"#.to_string()))))
}

pub async fn assign_permission_to_user_submit(
    State(state): State<AppState>,
    Json(payload): Json<AssignPermissionToUserForm>,
) -> Result<StatusCode, AppError> {
    state.permission_service.assign_to_user(&payload.user_id, &payload.permission_id).await?;
    Ok(StatusCode::OK)
}

pub async fn remove_permission_from_user_submit(
    State(state): State<AppState>,
    Path((user_id, permission_id)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    state.permission_service.remove_from_user(&user_id, &permission_id).await?;
    Ok(StatusCode::OK)
}

pub async fn assign_permission_to_role_submit(
    State(state): State<AppState>,
    Json(payload): Json<AssignPermissionToRoleForm>,
) -> Result<StatusCode, AppError> {
    state.permission_service.assign_to_role(&payload.role_id, &payload.permission_id).await?;
    Ok(StatusCode::OK)
}

pub async fn remove_permission_from_role_submit(
    State(state): State<AppState>,
    Path((role_id, permission_id)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    state.permission_service.remove_from_role(&role_id, &permission_id).await?;
    Ok(StatusCode::OK)
}

pub async fn create_permission_page(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Extension(auth_user): Extension<Option<AuthUser>>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;
    let mut ctx = tera::Context::new();
    let current_user = UserResponse {
        id: auth_user.id.clone(),
        username: auth_user.username.clone(),
        email: auth_user.email.clone(),
        created_at: "".to_string(),
        roles: auth_user.roles.clone(),
    };
    let admin = auth_user.roles.contains(&"admin".to_string());
    ctx.insert("user", &current_user);
    ctx.insert("admin", &admin);
    ctx.insert("user_permissions", &auth_user.permissions);
    ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);
    let rendered = state.tera.render("admin/permissions/create.html", &ctx).map_err(|_| AppError::TemplateError)?;
    Ok((token, rendered))
}

pub async fn edit_permission_page(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Extension(auth_user): Extension<Option<AuthUser>>,
    Path(permission_id): Path<String>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;
    let permission = state.permission_service.get_permission(&permission_id).await?;
    let role_count = state.permission_service.get_role_count(&permission_id).await?;

    let mut ctx = tera::Context::new();
    let current_user = UserResponse {
        id: auth_user.id.clone(),
        username: auth_user.username.clone(),
        email: auth_user.email.clone(),
        created_at: "".to_string(),
        roles: auth_user.roles.clone(),
    };
    let admin = auth_user.roles.contains(&"admin".to_string());
    ctx.insert("user", &current_user);
    ctx.insert("admin", &admin);
    ctx.insert("edit_permission", &permission);
    ctx.insert("role_count", &role_count);
    ctx.insert("user_permissions", &auth_user.permissions);

    ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);
    let rendered = state.tera.render("admin/permissions/edit.html", &ctx).map_err(|_| AppError::TemplateError)?;
    Ok((token, rendered))
}

pub async fn edit_permission_submit(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Path(permission_id): Path<String>,
    Form(payload): Form<UpdatePermissionForm>,
) -> Result<(axum_csrf::CsrfToken, (HeaderMap, Html<String>)), AppError> {
    token.verify(&payload.csrf_token).map_err(|_| AppError::InvalidCsrfToken)?;
    state.permission_service.update_permission(&permission_id, payload).await?;
    Ok((token, (HeaderMap::new(), Html(r#"<!DOCTYPE html><html><head><title>Permission Updated</title><meta http-equiv="refresh" content="0;url=/admin/permissions" /></head><body><p>Permission updated successfully! Redirecting...</p></body></html>"#.to_string()))))
}

pub async fn delete_permission_submit(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Path(permission_id): Path<String>,
    Form(payload): Form<serde_json::Value>,
) -> Result<(axum_csrf::CsrfToken, (HeaderMap, Html<String>)), AppError> {
    if let Some(t) = payload.get("csrf_token").and_then(|v| v.as_str()) {
        token.verify(t).map_err(|_| AppError::InvalidCsrfToken)?;
    } else {
        return Err(AppError::InvalidCsrfToken);
    }
    state.permission_service.delete_permission(&permission_id).await?;
    Ok((token, (HeaderMap::new(), Html(r#"<!DOCTYPE html><html><head><title>Permission Deleted</title><meta http-equiv="refresh" content="0;url=/admin/permissions" /></head><body><p>Permission deleted successfully! Redirecting...</p></body></html>"#.to_string()))))
}

pub async fn admin_list_permissions(
    State(state): State<AppState>,
) -> Result<Json<Vec<PermissionResponse>>, AppError> {
    let permissions = state.permission_service.get_all_permissions().await?;
    Ok(Json(permissions))
}

pub async fn get_user_permissions(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<Vec<Permission>>, AppError> {
    let permissions = state.permission_service.get_user_permissions(&user_id).await?;
    Ok(Json(permissions))
}

pub async fn get_role_permissions(
    State(state): State<AppState>,
    Path(role_id): Path<String>,
) -> Result<Json<Vec<Permission>>, AppError> {
    let permissions = state.permission_service.get_role_permissions(&role_id).await?;
    Ok(Json(permissions))
}
