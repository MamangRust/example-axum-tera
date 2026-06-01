use std::env;

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub server_port: u16,
    pub csrf_secret: String,
    pub enable_seeder: bool,
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();
        
        Self {
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite:auth_system.db?mode=rwc".to_string()),
            server_port: env::var("PORT")
                .unwrap_or_else(|_| "5000".to_string())
                .parse()
                .expect("PORT must be a number"),
            csrf_secret: env::var("CSRF_SECRET")
                .unwrap_or_else(|_| "this_is_a_very_long_and_secure_csrf_secret_key_that_is_exactly_64".to_string()),
            enable_seeder: env::var("ENABLE_SEEDER")
                .map(|v| v.to_lowercase() == "true")
                .unwrap_or(false),
        }
    }
}
