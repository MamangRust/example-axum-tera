use crate::tera_helpers::TeraTemplate;
use crate::dto::UserResponse;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("User not found")]
    UserNotFound,
    #[error("Invalid credentials")]
    InvalidCredentials,
    #[error("Unauthorized")]
    Unauthorized,
    #[error("User already exists")]
    UserAlreadyExists,
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
    #[error("Password hashing error")]
    PasswordHashError,
    #[error("Invalid session")]
    InvalidSession,
    #[error("Permission denied")]
    PermissionDenied,
    #[error("Template rendering error")]
    TemplateError,
    #[error("Resource not found")]
    NotFound,
    #[error("Invalid CSRF token")]
    InvalidCsrfToken,
    #[error("Internal server error")]
    InternalServerError,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::UserNotFound => (StatusCode::NOT_FOUND, "User not found"),
            AppError::InvalidCredentials => (StatusCode::UNAUTHORIZED, "Invalid credentials"),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized"),
            AppError::UserAlreadyExists => (StatusCode::CONFLICT, "User already exists"),
            AppError::DatabaseError(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
            AppError::PasswordHashError => (StatusCode::INTERNAL_SERVER_ERROR, "Password error"),
            AppError::InvalidSession => (StatusCode::UNAUTHORIZED, "Invalid session"),
            AppError::PermissionDenied => (StatusCode::FORBIDDEN, "Permission denied"),
            AppError::TemplateError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Template rendering error",
            ),
            AppError::InternalServerError => {
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
            }
            AppError::NotFound => (StatusCode::NOT_FOUND, "Resource not found"),
            AppError::InvalidCsrfToken => (StatusCode::FORBIDDEN, "Invalid CSRF token"),
        };

        match render_error_page(status.as_u16(), error_message) {
            Ok(html_response) => html_response.into_response(),
            Err(_) => {
                let body = Json(json!({
                    "error": error_message
                }));
                (status, body).into_response()
            }
        }
    }
}

fn render_error_page(
    error_code: u16,
    error_message: &str,
) -> Result<Html<String>, Box<dyn std::error::Error>> {
    let tera = TeraTemplate::new()?;

    let mut context = tera::Context::new();
    context.insert("error_code", &error_code);
    context.insert("error_message", &error_message);
    context.insert("show_login", &(error_code == 401 || error_code == 403));
    context.insert("show_traceback", &false);
    context.insert("user", &None::<UserResponse>);
    context.insert("user_permissions", &Vec::<String>::new());
    context.insert("admin", &false);

    let rendered = tera.render("errors/error.html", &context)?;
    Ok(rendered)
}
