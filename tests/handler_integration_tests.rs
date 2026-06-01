mod common;

use common::setup_test_db;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use example_auth_session_axum::{create_router, AppState, config::Config, tera_helpers::TeraTemplate};
use std::sync::Arc;
use tower::ServiceExt;

#[tokio::test]
async fn test_health_check() {
    let (ctx, _node) = setup_test_db().await;
    
    let app_state = AppState {
        config: Config::from_env(),
        tera: Arc::new(TeraTemplate::new().unwrap()),
        auth_service: ctx.auth_service.clone(),
        user_service: ctx.user_service.clone(),
        role_service: ctx.role_service.clone(),
        permission_service: ctx.permission_service.clone(),
    };

    let app = create_router(app_state);

    let response = app
        .oneshot(Request::builder().uri("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_login_page() {
    let (ctx, _node) = setup_test_db().await;
    
    let app_state = AppState {
        config: Config::from_env(),
        tera: Arc::new(TeraTemplate::new().unwrap()),
        auth_service: ctx.auth_service.clone(),
        user_service: ctx.user_service.clone(),
        role_service: ctx.role_service.clone(),
        permission_service: ctx.permission_service.clone(),
    };

    let app = create_router(app_state);

    let response = app
        .oneshot(Request::builder().uri("/login").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}
