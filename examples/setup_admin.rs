use sqlx::sqlite::SqlitePoolOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = "sqlite:auth_system.db";

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    sqlx::query(include_str!("../migrations/init.sql"))
        .execute(&pool)
        .await?;

    println!("Database initialized!");

    sqlx::query(include_str!("../seed_data.sql"))
        .execute(&pool)
        .await?;

    println!("Seed data loaded!");

    Ok(())
}
