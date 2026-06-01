mod common;

use common::setup_test_db;
use example_auth_session_axum::dto::{RegisterRequest, LoginRequest};

#[tokio::test]
async fn test_auth_service_register_login() {
    let (ctx, _node) = setup_test_db().await;

    // Register
    let payload = RegisterRequest {
        username: "newuser".to_string(),
        email: "new@example.com".to_string(),
        password: "password123".to_string(),
    };
    let response = ctx.auth_service.register(payload).await.expect("Failed to register");
    assert_eq!(response.user.username, "newuser");

    // Login
    let login_payload = LoginRequest {
        username: "newuser".to_string(),
        password: "password123".to_string(),
    };
    let response = ctx.auth_service.login(login_payload).await.expect("Failed to login");
    assert_eq!(response.user.username, "newuser");

    // Validate session
    let auth_user = ctx.auth_service.validate_session(&response.token).await.expect("Failed to validate session");
    assert_eq!(auth_user.id, response.user.id);
}

#[tokio::test]
async fn test_user_service_role_assignment() {
    let (ctx, _node) = setup_test_db().await;

    let user = ctx.user_repo.create("user1", "user1@example.com", "hash").await.unwrap();
    let role = ctx.role_repo.create("editor", None).await.unwrap();

    ctx.user_service.assign_role(&user.id, &role.id).await.expect("Failed to assign role");

    let roles = ctx.role_repo.get_user_roles(&user.id).await.unwrap();
    assert!(roles.iter().any(|r| r.name == "editor"));
}
