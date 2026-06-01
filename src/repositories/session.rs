use crate::models::session::*;
use sqlx::AnyPool;
use chrono::Utc;
use uuid::Uuid;
use super::replace_placeholders;

pub struct SessionRepository {
    pool: AnyPool,
    is_postgres: bool,
}

impl SessionRepository {
    pub fn new(pool: AnyPool, is_postgres: bool) -> Self {
        Self { pool, is_postgres }
    }

    fn is_postgres(&self) -> bool {
        self.is_postgres
    }

    pub async fn create(&self, user_id: &str, token: &str, expires_at: &str) -> Result<Session, sqlx::Error> {
        let id = Uuid::new_v4().to_string();
        let is_pg = self.is_postgres();

        let expires_at_placeholder = if is_pg { "CAST(? AS TIMESTAMP)" } else { "?" };
        let query = format!(
            "INSERT INTO sessions (id, user_id, token, expires_at, created_at) 
             VALUES (?, ?, ?, {}, CURRENT_TIMESTAMP) 
             RETURNING {}",
            expires_at_placeholder,
            super::session_fields(is_pg)
        );

        sqlx::query_as::<_, Session>(&replace_placeholders(&query, is_pg))
        .bind(&id)
        .bind(user_id)
        .bind(token)
        .bind(expires_at)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn get_by_token(&self, token: &str) -> Result<Session, sqlx::Error> {
        let is_pg = self.is_postgres();
        let expires_at_cast = if is_pg { "CAST(? AS TIMESTAMP)" } else { "?" };
        sqlx::query_as::<_, Session>(&replace_placeholders(&format!("SELECT {} FROM sessions WHERE token = ? AND expires_at > {}", super::session_fields(is_pg), expires_at_cast), is_pg))
            .bind(token)
            .bind(Utc::now().to_rfc3339())
            .fetch_one(&self.pool)
            .await
    }

    pub async fn delete_by_user_id(&self, user_id: &str) -> Result<(), sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query(&replace_placeholders("DELETE FROM sessions WHERE user_id = ?", is_pg))
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
