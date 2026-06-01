use std::net::SocketAddr;
use std::sync::Arc;
use example_auth_session_axum::{
    config::Config,
    repositories::{UserRepository, SessionRepository, RoleRepository, PermissionRepository},
    services::{AuthService, UserService, RoleService, PermissionService},
    tera_helpers::TeraTemplate,
    AppState, create_router,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    sqlx::any::install_default_drivers();

    let config = Config::from_env();

    let pool = sqlx::any::AnyPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await?;

    let is_postgres = config.database_url.starts_with("postgres://") || config.database_url.starts_with("postgresql://");

    // Simple migration (only for SQLite for now, or use a more robust way)
    if !is_postgres {
        sqlx::query(include_str!("../migrations/init.sql"))
            .execute(&pool)
            .await
            .ok();
    }

    if config.enable_seeder {
        tracing::warn!("ENABLE_SEEDER is true! Running database seeder...");
        match sqlx::query(include_str!("../seed/seed_data.sql"))
            .execute(&pool)
            .await
        {
            Ok(_) => tracing::info!("Database seeded successfully!"),
            Err(e) => tracing::error!("Failed to seed database: {}", e),
        }
    }

    let user_repo = Arc::new(UserRepository::new(pool.clone(), is_postgres));
    let session_repo = Arc::new(SessionRepository::new(pool.clone(), is_postgres));
    let role_repo = Arc::new(RoleRepository::new(pool.clone(), is_postgres));
    let permission_repo = Arc::new(PermissionRepository::new(pool.clone(), is_postgres));

    let auth_service = Arc::new(AuthService::new(
        user_repo.clone(),
        session_repo.clone(),
        role_repo.clone(),
        permission_repo.clone(),
    ));
    let user_service = Arc::new(UserService::new(user_repo.clone(), role_repo.clone()));
    let role_service = Arc::new(RoleService::new(role_repo.clone()));
    let permission_service = Arc::new(PermissionService::new(permission_repo.clone()));

    let tera = TeraTemplate::new().map_err(|e| format!("Failed to initialize templates: {}", e))?;
    let app_state = AppState {
        config: config.clone(),
        tera: Arc::new(tera),
        auth_service,
        user_service,
        role_service,
        permission_service,
    };

    let app = create_router(app_state);

    let addr = SocketAddr::from(([127, 0, 0, 1], config.server_port));
    tracing::info!("listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
