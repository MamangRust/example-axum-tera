use crate::{
    errors::AppError,
    dto::*,
    AppState,
};
use axum::{
    extract::{State},
    http::{
        header::{HeaderMap, SET_COOKIE},
        StatusCode,
    },
    response::Html,
    Form, Json,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct LoginForm {
    pub username: String,
    pub password: String,
    pub csrf_token: String,
}

#[derive(Deserialize)]
pub struct RegisterForm {
    pub username: String,
    pub email: String,
    pub password: String,
    pub csrf_token: String,
}

// Helper function to create session cookie
fn create_session_cookie(token: &str) -> String {
    format!(
        "session_token={}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age={}",
        token,
        7 * 24 * 60 * 60
    )
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let auth_response = state.auth_service.register(payload).await?;
    Ok((StatusCode::CREATED, Json(auth_response)))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let auth_response = state.auth_service.login(payload).await?;
    Ok(Json(auth_response))
}

pub async fn logout(
    State(state): State<AppState>,
    axum::extract::Extension(auth_user): axum::extract::Extension<Option<AuthUser>>,
) -> Result<Json<serde_json::Value>, AppError> {
    let user = auth_user.ok_or(AppError::Unauthorized)?;
    state.auth_service.logout(&user.id).await?;
    Ok(Json(serde_json::json!({"message": "Logged out successfully"})))
}

pub async fn get_current_user(
    axum::extract::Extension(auth_user): axum::extract::Extension<Option<AuthUser>>,
) -> Result<Json<UserResponse>, AppError> {
    let auth_user = auth_user.ok_or(AppError::Unauthorized)?;
    Ok(Json(UserResponse {
        id: auth_user.id,
        username: auth_user.username,
        email: auth_user.email,
        created_at: "".to_string(),
        roles: auth_user.roles,
    }))
}

// HTML Handlers
pub async fn login_page(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    let mut ctx = tera::Context::new();
    ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);
    ctx.insert("user", &None::<UserResponse>);
    ctx.insert("user_permissions", &Vec::<String>::new());
    ctx.insert("admin", &false);
    
    let rendered = state.tera.render("auth/login.html", &ctx)
        .map_err(|_| AppError::TemplateError)?;
    Ok((token, rendered))
}

pub async fn login_submit(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Form(payload): Form<LoginForm>,
) -> Result<(axum_csrf::CsrfToken, (HeaderMap, Html<String>)), AppError> {
    token.verify(&payload.csrf_token).map_err(|_| AppError::InvalidCsrfToken)?;
    let auth_response = state.auth_service.login(LoginRequest {
        username: payload.username,
        password: payload.password,
    }).await?;

    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, create_session_cookie(&auth_response.token).parse().map_err(|_| AppError::InternalServerError)?);

    let redirect_url = "/";

    let html = Html(format!(
        r#"<!DOCTYPE html><html><head><title>Login Successful</title><meta http-equiv="refresh" content="0;url={}" /></head><body><p>Login successful! Redirecting...</p></body></html>"#,
        redirect_url
    ));

    Ok((token, (headers, html)))
}

pub async fn register_page(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
) -> Result<(axum_csrf::CsrfToken, Html<String>), AppError> {
    let mut ctx = tera::Context::new();
    ctx.insert("csrf_token", &token.authenticity_token().map_err(|_| AppError::InternalServerError)?);
    ctx.insert("user", &None::<UserResponse>);
    ctx.insert("user_permissions", &Vec::<String>::new());
    ctx.insert("admin", &false);

    let rendered = state.tera.render("auth/register.html", &ctx)
        .map_err(|_| AppError::TemplateError)?;
    Ok((token, rendered))
}

pub async fn register_submit(
    State(state): State<AppState>,
    token: axum_csrf::CsrfToken,
    Form(payload): Form<RegisterForm>,
) -> Result<(axum_csrf::CsrfToken, (HeaderMap, Html<String>)), AppError> {
    token.verify(&payload.csrf_token).map_err(|_| AppError::InvalidCsrfToken)?;
    let auth_response = state.auth_service.register(RegisterRequest {
        username: payload.username,
        email: payload.email,
        password: payload.password,
    }).await?;

    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, create_session_cookie(&auth_response.token).parse().unwrap());

    let html = Html(
        r#"<!DOCTYPE html><html><head><title>Registration Successful</title><meta http-equiv="refresh" content="0;url=/" /></head><body><p>Registration successful! Redirecting to dashboard...</p></body></html>"#
        .to_string(),
    );

    Ok((token, (headers, html)))
}

pub async fn logout_page() -> (HeaderMap, Html<String>) {
    let mut headers = HeaderMap::new();
    headers.insert(
        SET_COOKIE,
        "session_token=; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=0"
            .parse()
            .unwrap(),
    );

    let html = Html(
        r#"<!DOCTYPE html><html><head><title>Logout</title><meta http-equiv="refresh" content="1;url=/login" /></head><body><p>You have been logged out. Redirecting to login...</p></body></html>"#
        .to_string(),
    );

    (headers, html)
}
