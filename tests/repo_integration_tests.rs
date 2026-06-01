mod common;

use common::setup_test_db;

#[tokio::test]
async fn test_user_repository_crud() {
    let (ctx, _node) = setup_test_db().await;

    // Create user
    let user = ctx.user_repo.create("testuser", "test@example.com", "hash").await.expect("Failed to create user");
    assert_eq!(user.username, "testuser");
    assert_eq!(user.email, "test@example.com");

    // Get user
    let fetched = ctx.user_repo.get_by_id(&user.id).await.expect("Failed to get user");
    assert_eq!(fetched.username, "testuser");

    // Update user
    let updated = ctx.user_repo.update(&user.id, "updateduser", "updated@example.com").await.expect("Failed to update user");
    assert_eq!(updated.username, "updateduser");

    // Delete user
    ctx.user_repo.delete(&user.id).await.expect("Failed to delete user");
    let result = ctx.user_repo.get_by_id(&user.id).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_role_repository() {
    let (ctx, _node) = setup_test_db().await;

    let role = ctx.role_repo.create("test-role", Some("Test Role")).await.expect("Failed to create role");
    assert_eq!(role.name, "test-role");

    let fetched = ctx.role_repo.get_by_name("test-role").await.expect("Failed to get role");
    assert_eq!(fetched.id, role.id);
}

#[tokio::test]
async fn test_permission_repository() {
    let (ctx, _node) = setup_test_db().await;

    let perm = ctx.permission_repo.create("users:read", Some("Read users")).await.expect("Failed to create permission");
    assert_eq!(perm.name, "users:read");
}
