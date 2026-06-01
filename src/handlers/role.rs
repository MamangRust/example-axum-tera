use crate::{
    errors::AppError,
    dto::*,
    AppState,
};
use axum::{
    extract::{State, Path},
    response::{Html},
    Form,
};
use axum::extract::Extension;
use axum::http::HeaderMap;

pub async fn admin_roles_page(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Extension(auth_user): Extension<Option<AuthUser>>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;

    if !auth_user.permissions.contains(&"roles:read".to_string()) && !auth_user.roles.contains(&"admin".to_string()) {
        // Redacted for brevity, similar to permission denied seen before
        return Err(AppError::PermissionDenied);
    }

    let role_responses = state.role_service.get_all_roles().await?;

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
    ctx.insert("roles", &role_responses);
    ctx.insert("user_permissions", &auth_user.permissions);
    ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);

    let rendered = state.tera.render("admin/roles/roles.html", &ctx).map_err(|_| AppError::TemplateError)?;
    Ok((token, rendered))
}

pub async fn create_role_page(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Extension(auth_user): Extension<Option<AuthUser>>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;
    // ... permission check ...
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
    let rendered = state.tera.render("admin/roles/create.html", &ctx).map_err(|_| AppError::TemplateError)?;
    Ok((token, rendered))
}

pub async fn create_role_submit(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Extension(auth_user): Extension<Option<AuthUser>>,
    Form(payload): Form<CreateRoleForm>,
) -> Result<(axum_csrf::CsrfToken, (HeaderMap, Html<String>)), AppError> {
    token.verify(&payload.csrf_token).map_err(|_| AppError::InvalidCsrfToken)?;
    let _ = auth_user.ok_or(AppError::Unauthorized)?;
    state.role_service.create_role(payload).await?;
    Ok((token, (HeaderMap::new(), Html(r#"<!DOCTYPE html><html><head><title>Role Created</title><meta http-equiv="refresh" content="0;url=/admin/roles" /></head><body><p>Role created successfully! Redirecting...</p></body></html>"#.to_string()))))
}

pub async fn edit_role_page(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Extension(auth_user): Extension<Option<AuthUser>>,
    Path(role_id): Path<String>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;
    let role = state.role_service.get_role(&role_id).await?;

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
    ctx.insert("edit_role", &role);
    ctx.insert("user_permissions", &auth_user.permissions);

    ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);
    let rendered = state.tera.render("admin/roles/edit.html", &ctx).map_err(|_| AppError::TemplateError)?;
    Ok((token, rendered))
}

pub async fn edit_role_submit(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Path(role_id): Path<String>,
    Form(payload): Form<UpdateRoleForm>,
) -> Result<(axum_csrf::CsrfToken, (HeaderMap, Html<String>)), AppError> {
    token.verify(&payload.csrf_token).map_err(|_| AppError::InvalidCsrfToken)?;
    state.role_service.update_role(&role_id, payload).await?;
    Ok((token, (HeaderMap::new(), Html(r#"<!DOCTYPE html><html><head><title>Role Updated</title><meta http-equiv="refresh" content="0;url=/admin/roles" /></head><body><p>Role updated successfully! Redirecting...</p></body></html>"#.to_string()))))
}

pub async fn delete_role_submit(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Path(role_id): Path<String>,
    // In our UI, delete is a POST request within a form, so it should include the token.
    // We'll need to define a simple form for this if we want to extract it via Form.
    // Alternatively, we can check token.verify_from_form_body(&body) but that's more complex.
    // Let's use a hidden input in the form and deserialize it.
    Form(payload): Form<serde_json::Value>, 
) -> Result<(axum_csrf::CsrfToken, (HeaderMap, Html<String>)), AppError> {
    if let Some(t) = payload.get("csrf_token").and_then(|v| v.as_str()) {
        token.verify(t).map_err(|_| AppError::InvalidCsrfToken)?;
    } else {
        return Err(AppError::InvalidCsrfToken);
    }
    state.role_service.delete_role(&role_id).await?;
    Ok((token, (HeaderMap::new(), Html(r#"<!DOCTYPE html><html><head><title>Role Deleted</title><meta http-equiv="refresh" content="0;url=/admin/roles" /></head><body><p>Role deleted successfully! Redirecting...</p></body></html>"#.to_string()))))
}
