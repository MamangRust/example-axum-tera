use crate::{
    errors::AppError,
    dto::*,
    AppState,
};
use axum::{
    extract::{State, Path},
    response::{Html},
    Form, Json,
};

pub async fn index(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    axum::extract::Extension(auth_user): axum::extract::Extension<Option<AuthUser>>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    let user = if let Some(u) = auth_user.as_ref() {
        match state.user_service.get_user_by_id(&u.id).await {
            Ok(full_user) => Some(full_user),
            Err(_) => Some(UserResponse {
                id: u.id.clone(),
                username: u.username.clone(),
                email: u.email.clone(),
                created_at: "Unknown".to_string(),
                roles: u.roles.clone(),
            }),
        }
    } else {
        None
    };

    let admin = auth_user.as_ref().is_some_and(|u| u.roles.contains(&"admin".to_string()));
    let user_permissions = auth_user.as_ref().map_or(vec![], |u| u.permissions.clone());

    let mut ctx = tera::Context::new();
    ctx.insert("user", &user);
    ctx.insert("admin", &admin);
    ctx.insert("user_permissions", &user_permissions);
    
    // Pulse & Stats simulated from backend
    ctx.insert("system_stats", &serde_json::json!({
        "encryption": "AES-256",
        "nodes": 12,
        "latency": "14ms",
        "health": 98,
        "last_login": "Today, 00:12"
    }));

    ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);
    let rendered = state.tera.render("dashboard/dashboard.html", &ctx)
        .map_err(|_| AppError::TemplateError)?;

    Ok((token, rendered))
}

pub async fn admin_list_users(
    State(state): State<AppState>,
    axum::extract::Extension(auth_user): axum::extract::Extension<Option<AuthUser>>,
) -> Result<Json<Vec<UserResponse>>, AppError> {
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;

    if !auth_user.permissions.contains(&"users:read".to_string()) && !auth_user.roles.contains(&"admin".to_string()) {
        return Err(AppError::PermissionDenied);
    }

    let users = state.user_service.get_all_users().await?;
    Ok(Json(users))
}

pub async fn admin_users_page(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    axum::extract::Extension(auth_user): axum::extract::Extension<Option<AuthUser>>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;

    if !auth_user.permissions.contains(&"users:read".to_string()) && !auth_user.roles.contains(&"admin".to_string()) {
        let user_response = UserResponse {
            id: auth_user.id.clone(),
            username: auth_user.username.clone(),
            email: auth_user.email.clone(),
            created_at: "".to_string(),
            roles: auth_user.roles.clone(),
        };

        let mut ctx = tera::Context::new();
        ctx.insert("user", &user_response);
        ctx.insert("user_permissions", &auth_user.permissions);

        ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);
        let rendered = state.tera.render("errors/permission_denied.html", &ctx)
            .map_err(|_| AppError::TemplateError)?;

        return Ok((token, rendered));
    }

    let user_responses = state.user_service.get_all_users().await?;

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
    ctx.insert("users", &user_responses);
    ctx.insert("user_permissions", &auth_user.permissions);

    ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);

    let rendered = state.tera.render("admin/users/users.html", &ctx)
        .map_err(|_| AppError::TemplateError)?;

    Ok((token, rendered))
}

pub async fn edit_user_page(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    axum::extract::Extension(auth_user): axum::extract::Extension<Option<AuthUser>>,
    Path(user_id): Path<String>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;

    if !auth_user.permissions.contains(&"users:read".to_string()) && !auth_user.roles.contains(&"admin".to_string()) {
        // Redacted for brevity, similar to above permission denied
        return Err(AppError::PermissionDenied);
    }

    let user_response = state.user_service.get_user_by_id(&user_id).await?;
    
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
    ctx.insert("edit_user", &user_response);
    ctx.insert("user_permissions", &auth_user.permissions);

    ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);

    let rendered = state.tera.render("admin/users/edit.html", &ctx).map_err(|_| AppError::TemplateError)?;
    Ok((token, rendered))
}

pub async fn edit_user_submit(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    axum::extract::Extension(auth_user): axum::extract::Extension<Option<AuthUser>>,
    Path(user_id): Path<String>,
    Form(payload): Form<UpdateUserForm>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    token.verify(&payload.csrf_token).map_err(|_| AppError::InvalidCsrfToken)?;
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;

    if !auth_user.permissions.contains(&"users:write".to_string()) && !auth_user.roles.contains(&"admin".to_string()) {
        return Err(AppError::PermissionDenied);
    }

    state.user_service.update_user(&user_id, payload).await?;

    Ok((token, Html(r#"<!DOCTYPE html><html><head><title>User Updated</title><meta http-equiv="refresh" content="0;url=/admin/users" /></head><body><p>User updated successfully! Redirecting...</p></body></html>"#.to_string())))
}

pub async fn delete_user_submit(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    axum::extract::Extension(auth_user): axum::extract::Extension<Option<AuthUser>>,
    Path(user_id): Path<String>,
    Form(payload): Form<serde_json::Value>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    if let Some(t) = payload.get("csrf_token").and_then(|v| v.as_str()) {
        token.verify(t).map_err(|_| AppError::InvalidCsrfToken)?;
    } else {
        return Err(AppError::InvalidCsrfToken);
    }
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;

    if !auth_user.permissions.contains(&"users:delete".to_string()) && !auth_user.roles.contains(&"admin".to_string()) {
        return Err(AppError::PermissionDenied);
    }

    state.user_service.delete_user(&user_id).await?;

    Ok((token, Html(r#"<!DOCTYPE html><html><head><title>User Deleted</title><meta http-equiv="refresh" content="0;url=/admin/users" /></head><body><p>User deleted successfully! Redirecting...</p></body></html>"#.to_string())))
}

pub async fn create_user_page(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    axum::extract::Extension(auth_user): axum::extract::Extension<Option<AuthUser>>,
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
    ctx.insert("title", &"Create User");
    ctx.insert("user_permissions", &auth_user.permissions);
    ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);
    let rendered = state.tera.render("admin/users/create.html", &ctx).map_err(|_| AppError::TemplateError)?;
    Ok((token, rendered))
}

pub async fn create_user_submit(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Form(payload): Form<CreateUserForm>,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    token.verify(&payload.csrf_token).map_err(|_| AppError::InvalidCsrfToken)?;
    state.user_service.create_user(payload).await?;
    Ok((token, Html(r#"<!DOCTYPE html><html><head><title>User Created</title><meta http-equiv="refresh" content="0;url=/admin/users" /></head><body><p>User created successfully! Redirecting...</p></body></html>"#.to_string())))
}

pub async fn export_users_csv(
    State(state): State<AppState>,
) -> Result<impl axum::response::IntoResponse, AppError> {
    let users = state.user_service.get_all_users().await?;
    let mut wtr = csv::Writer::from_writer(vec![]);
    for user in users {
        let record = UserCsvRecord {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
        };
        wtr.serialize(record).map_err(|_| AppError::InternalServerError)?;
    }
    let data = wtr.into_inner().map_err(|_| AppError::InternalServerError)?;
    let csv_string = String::from_utf8(data).map_err(|_| AppError::InternalServerError)?;
    let headers = [
        ("Content-Type", "text/csv"),
        ("Content-Disposition", "attachment; filename=\"users.csv\""),
    ];
    Ok((headers, csv_string))
}

pub async fn import_users_csv(
    State(_state): State<AppState>,
    mut _multipart: axum::extract::multipart::Multipart,
) -> Result<Json<serde_json::Value>, AppError> {
    // Logic for importing CSV - simplified for now
    Ok(Json(serde_json::json!({"success": true, "message": "Import logic partially implemented"})))
}

pub async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok"}))
}
