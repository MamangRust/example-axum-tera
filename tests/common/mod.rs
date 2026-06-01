use sqlx::AnyPool;
use testcontainers::ImageExt;
use testcontainers::runners::AsyncRunner;
use testcontainers_modules::postgres::Postgres;
use std::sync::Arc;
use example_auth_session_axum::{
    repositories::{UserRepository, SessionRepository, RoleRepository, PermissionRepository},
    services::{AuthService, UserService, RoleService, PermissionService},
    repositories::replace_placeholders,
};

pub struct TestContext {
    pub pool: AnyPool,
    pub user_repo: Arc<UserRepository>,
    pub session_repo: Arc<SessionRepository>,
    pub role_repo: Arc<RoleRepository>,
    pub permission_repo: Arc<PermissionRepository>,
    pub auth_service: Arc<AuthService>,
    pub user_service: Arc<UserService>,
    pub role_service: Arc<RoleService>,
    pub permission_service: Arc<PermissionService>,
}

pub async fn setup_test_db() -> (TestContext, testcontainers::ContainerAsync<Postgres>) {
    sqlx::any::install_default_drivers();
    println!("Starting Postgres:15-alpine container...");
    let node = Postgres::default()
        .with_tag("15-alpine")
        .start()
        .await
        .expect("Failed to start Postgres container");
    println!("Container started.");
    let host = node.get_host().await.expect("Failed to get host");
    let port = node.get_host_port_ipv4(5432).await.expect("Failed to get port");
    let conn_str = format!("postgres://postgres:postgres@{}:{}/postgres", host, port);
    println!("Connecting to {}...", conn_str);

    let pool = AnyPool::connect(&conn_str).await.expect("Failed to connect to test database");
    println!("Connected to database.");

    // Run migrations
    let migration = include_str!("../../migrations/init.sql");
    let migration_pg = replace_placeholders(migration, true);
    
    // Split migration into individual statements
    for statement in migration_pg.split(';') {
        let trimmed = statement.trim();
        if !trimmed.is_empty() {
            sqlx::query(trimmed).execute(&pool).await.expect(&format!("Failed to run migration statement: {}", trimmed));
        }
    }

    let user_repo = Arc::new(UserRepository::new(pool.clone(), true));
    let session_repo = Arc::new(SessionRepository::new(pool.clone(), true));
    let role_repo = Arc::new(RoleRepository::new(pool.clone(), true));
    let permission_repo = Arc::new(PermissionRepository::new(pool.clone(), true));

    let auth_service = Arc::new(AuthService::new(
        user_repo.clone(),
        session_repo.clone(),
        role_repo.clone(),
        permission_repo.clone(),
    ));
    let user_service = Arc::new(UserService::new(user_repo.clone(), role_repo.clone()));
    let role_service = Arc::new(RoleService::new(role_repo.clone()));
    let permission_service = Arc::new(PermissionService::new(permission_repo.clone()));

    (TestContext {
        pool,
        user_repo,
        session_repo,
        role_repo,
        permission_repo,
        auth_service,
        user_service,
        role_service,
        permission_service,
    }, node)
}
