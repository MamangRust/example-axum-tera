use crate::models::role::*;
use sqlx::AnyPool;
use uuid::Uuid;
use super::replace_placeholders;

pub struct RoleRepository {
    pool: AnyPool,
    is_postgres: bool,
}

impl RoleRepository {
    pub fn new(pool: AnyPool, is_postgres: bool) -> Self {
        Self { pool, is_postgres }
    }

    fn is_postgres(&self) -> bool {
        self.is_postgres
    }

    pub async fn create(&self, name: &str, description: Option<&str>) -> Result<Role, sqlx::Error> {
        let id = Uuid::new_v4().to_string();
        let is_pg = self.is_postgres();

        sqlx::query_as::<_, Role>(
            &replace_placeholders(
            &format!("INSERT INTO roles (id, name, description, created_at) 
             VALUES (?, ?, ?, CURRENT_TIMESTAMP) RETURNING {}", super::role_fields(is_pg)), is_pg),
        )
        .bind(&id)
        .bind(name)
        .bind(description)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn get_by_id(&self, id: &str) -> Result<Role, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, Role>(&replace_placeholders(&format!("SELECT {} FROM roles WHERE id = ?", super::role_fields(is_pg)), is_pg))
            .bind(id)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn get_by_name(&self, name: &str) -> Result<Role, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, Role>(&replace_placeholders(&format!("SELECT {} FROM roles WHERE name = ?", super::role_fields(is_pg)), is_pg))
            .bind(name)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn get_all(&self) -> Result<Vec<Role>, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, Role>(&format!("SELECT {} FROM roles ORDER BY created_at DESC", super::role_fields(is_pg)))
            .fetch_all(&self.pool)
            .await
    }

    pub async fn update(&self, id: &str, name: &str, description: Option<&str>) -> Result<Role, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, Role>(&replace_placeholders(&format!("UPDATE roles SET name = ?, description = ? WHERE id = ? 
             RETURNING {}", super::role_fields(is_pg)), is_pg))
            .bind(name)
            .bind(description)
            .bind(id)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn delete(&self, id: &str) -> Result<(), sqlx::Error> {
        let is_pg = self.is_postgres();
        let mut tx = self.pool.begin().await?;

        sqlx::query(&replace_placeholders("DELETE FROM role_permissions WHERE role_id = ?", is_pg))
            .bind(id)
            .execute(&mut *tx)
            .await?;

        sqlx::query(&replace_placeholders("DELETE FROM user_roles WHERE role_id = ?", is_pg))
            .bind(id)
            .execute(&mut *tx)
            .await?;

        sqlx::query(&replace_placeholders("DELETE FROM roles WHERE id = ?", is_pg))
            .bind(id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn assign_to_user(&self, user_id: &str, role_id: &str) -> Result<(), sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query(&replace_placeholders("INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)", is_pg))
            .bind(user_id)
            .bind(role_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_user_roles(&self, user_id: &str) -> Result<Vec<Role>, sqlx::Error> {
        let is_pg = self.is_postgres();
        let fields = super::role_fields(is_pg);
        // We need to prefix the fields if we are joining
        let fields_with_prefix = if is_pg {
            fields.replace("id, name, description, CAST(created_at", "r.id, r.name, CAST(r.description AS TEXT) as description, CAST(r.created_at")
        } else {
            "r.*".to_string()
        };

        sqlx::query_as::<_, Role>(
            &replace_placeholders(&format!("SELECT {} FROM roles r 
             JOIN user_roles ur ON r.id = ur.role_id 
             WHERE ur.user_id = ?", fields_with_prefix), is_pg),
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn get_user_count(&self, role_id: &str) -> Result<i64, sqlx::Error> {
        let is_pg = self.is_postgres();
        let result: Option<i64> =
            sqlx::query_scalar(&replace_placeholders("SELECT COUNT(*) FROM user_roles WHERE role_id = ?", is_pg))
                .bind(role_id)
                .fetch_one(&self.pool)
                .await?;

        Ok(result.unwrap_or(0))
    }
}
