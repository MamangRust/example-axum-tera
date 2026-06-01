use crate::models::user::*;
use sqlx::AnyPool;
use uuid::Uuid;
use super::replace_placeholders;

pub struct UserRepository {
    pool: AnyPool,
    is_postgres: bool,
}

impl UserRepository {
    pub fn new(pool: AnyPool, is_postgres: bool) -> Self {
        Self { pool, is_postgres }
    }

    fn is_postgres(&self) -> bool {
        self.is_postgres
    }

    pub async fn create(&self, username: &str, email: &str, password_hash: &str) -> Result<User, sqlx::Error> {
        let id = Uuid::new_v4().to_string();
        let is_pg = self.is_postgres();

        sqlx::query_as::<_, User>(
            &replace_placeholders(
            &format!("INSERT INTO users (id, username, email, password_hash, created_at, updated_at) 
             VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) RETURNING {}", super::user_fields(is_pg)), is_pg),
        )
        .bind(&id)
        .bind(username)
        .bind(email)
        .bind(password_hash)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn get_by_username(&self, username: &str) -> Result<User, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, User>(&replace_placeholders(&format!("SELECT {} FROM users WHERE username = ?", super::user_fields(is_pg)), is_pg))
            .bind(username)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn get_by_id(&self, id: &str) -> Result<User, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, User>(&replace_placeholders(&format!("SELECT {} FROM users WHERE id = ?", super::user_fields(is_pg)), is_pg))
            .bind(id)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn get_all(&self) -> Result<Vec<User>, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, User>(&format!("SELECT {} FROM users ORDER BY created_at DESC", super::user_fields(is_pg)))
            .fetch_all(&self.pool)
            .await
    }

    pub async fn update(&self, id: &str, username: &str, email: &str) -> Result<User, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, User>(
            &replace_placeholders(&format!("UPDATE users SET username = ?, email = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? 
             RETURNING {}", super::user_fields(is_pg)), is_pg),
        )
        .bind(username)
        .bind(email)
        .bind(id)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn delete(&self, id: &str) -> Result<(), sqlx::Error> {
        let is_pg = self.is_postgres();
        let mut tx = self.pool.begin().await?;

        sqlx::query(&replace_placeholders("DELETE FROM user_roles WHERE user_id = ?", is_pg))
            .bind(id)
            .execute(&mut *tx)
            .await?;

        sqlx::query(&replace_placeholders("DELETE FROM sessions WHERE user_id = ?", is_pg))
            .bind(id)
            .execute(&mut *tx)
            .await?;

        sqlx::query(&replace_placeholders("DELETE FROM users WHERE id = ?", is_pg))
            .bind(id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }
}
