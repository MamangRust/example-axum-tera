use crate::{dto::AuthUser, AppState};
use axum::{
    extract::{Request, State},
    http::header::HeaderMap,
    middleware::Next,
    response::Response,
};

pub async fn auth_middleware(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Response {
    let mut token = None;

    let auth_header = headers.get("Authorization").and_then(|h| h.to_str().ok());

    if let Some(auth_header) = auth_header {
        if let Some(t) = auth_header.strip_prefix("Bearer ") {
            token = Some(t.to_string());
        }
    }

    if token.is_none() {
        if let Some(cookie_header) = headers.get("Cookie").and_then(|h| h.to_str().ok()) {
            for cookie in cookie_header.split(';') {
                let cookie = cookie.trim();
                if let Some(t) = cookie.strip_prefix("session_token=") {
                    token = Some(t.to_string());
                    break;
                }
            }
        }
    }

    if let Some(token) = token {
        if let Ok(auth_user) = state.auth_service.validate_session(&token).await {
            request.extensions_mut().insert(Some(auth_user));
            return next.run(request).await;
        }
    }

    request.extensions_mut().insert(None::<AuthUser>);
    next.run(request).await
}
