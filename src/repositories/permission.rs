use crate::models::permission::*;
use sqlx::AnyPool;
use uuid::Uuid;
use super::replace_placeholders;

pub struct PermissionRepository {
    pool: AnyPool,
    is_postgres: bool,
}

impl PermissionRepository {
    pub fn new(pool: AnyPool, is_postgres: bool) -> Self {
        Self { pool, is_postgres }
    }

    fn is_postgres(&self) -> bool {
        self.is_postgres
    }

    pub async fn create(&self, name: &str, description: Option<&str>) -> Result<Permission, sqlx::Error> {
        let id = Uuid::new_v4().to_string();
        let is_pg = self.is_postgres();

        sqlx::query_as::<_, Permission>(
            &replace_placeholders(
            &format!("INSERT INTO permissions (id, name, description, created_at, updated_at) 
             VALUES (?, ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) RETURNING {}", super::permission_fields(is_pg)), is_pg),
        )
        .bind(&id)
        .bind(name)
        .bind(description)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn get_by_id(&self, id: &str) -> Result<Permission, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, Permission>(&replace_placeholders(&format!("SELECT {} FROM permissions WHERE id = ?", super::permission_fields(is_pg)), is_pg))
            .bind(id)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn get_all(&self) -> Result<Vec<Permission>, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, Permission>(&format!("SELECT {} FROM permissions ORDER BY created_at DESC", super::permission_fields(is_pg)))
            .fetch_all(&self.pool)
            .await
    }

    pub async fn update(&self, id: &str, name: &str, description: Option<&str>) -> Result<Permission, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, Permission>(
            &replace_placeholders(&format!("UPDATE permissions SET name = ?, description = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? 
             RETURNING {}", super::permission_fields(is_pg)), is_pg),
        )
        .bind(name)
        .bind(description)
        .bind(id)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn delete(&self, id: &str) -> Result<(), sqlx::Error> {
        let is_pg = self.is_postgres();
        let mut tx = self.pool.begin().await?;

        sqlx::query(&replace_placeholders("DELETE FROM role_permissions WHERE permission_id = ?", is_pg))
            .bind(id)
            .execute(&mut *tx)
            .await?;

        sqlx::query(&replace_placeholders("DELETE FROM permissions WHERE id = ?", is_pg))
            .bind(id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn get_user_permissions(&self, user_id: &str) -> Result<Vec<Permission>, sqlx::Error> {
        let is_pg = self.is_postgres();
        let fields = super::permission_fields(is_pg);
        let fields_with_prefix = if is_pg {
            fields.replace("id, name, CAST(description", "p.id, p.name, CAST(p.description")
                  .replace("CAST(created_at", "CAST(p.created_at")
                  .replace("CAST(updated_at", "CAST(p.updated_at")
        } else {
            "p.*".to_string()
        };

        sqlx::query_as::<_, Permission>(
            &replace_placeholders(&format!("SELECT DISTINCT {} FROM permissions p 
             JOIN role_permissions rp ON p.id = rp.permission_id 
             JOIN user_roles ur ON rp.role_id = ur.role_id 
             WHERE ur.user_id = ?", fields_with_prefix), is_pg),
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn get_user_all_permissions(&self, user_id: &str) -> Result<Vec<Permission>, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_as::<_, Permission>(
            &replace_placeholders(&format!("SELECT DISTINCT {} FROM permissions p
             LEFT JOIN role_permissions rp ON p.id = rp.permission_id
             LEFT JOIN user_roles ur ON rp.role_id = ur.role_id
             LEFT JOIN user_permissions up ON p.id = up.permission_id
             WHERE ur.user_id = ? OR up.user_id = ?", super::permission_fields(is_pg)), is_pg),
        )
        .bind(user_id)
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn assign_to_user(&self, user_id: &str, permission_id: &str) -> Result<(), sqlx::Error> {
        let is_pg = self.is_postgres();
        let mut sql = "INSERT INTO user_permissions (user_id, permission_id) VALUES (?, ?)".to_string();
        if is_pg {
            sql.push_str(" ON CONFLICT DO NOTHING");
        } else {
            sql = sql.replace("INSERT INTO", "INSERT OR IGNORE INTO");
        }
        
        sqlx::query(&replace_placeholders(&sql, is_pg))
            .bind(user_id)
            .bind(permission_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn remove_from_user(&self, user_id: &str, permission_id: &str) -> Result<(), sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query(&replace_placeholders("DELETE FROM user_permissions WHERE user_id = ? AND permission_id = ?", is_pg))
            .bind(user_id)
            .bind(permission_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn assign_to_role(&self, role_id: &str, permission_id: &str) -> Result<(), sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query(&replace_placeholders("INSERT INTO role_permissions (role_id, permission_id) VALUES (?, ?)", is_pg))
            .bind(role_id)
            .bind(permission_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn remove_from_role(&self, role_id: &str, permission_id: &str) -> Result<(), sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query(&replace_placeholders("DELETE FROM role_permissions WHERE role_id = ? AND permission_id = ?", is_pg))
            .bind(role_id)
            .bind(permission_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_role_permissions(&self, role_id: &str) -> Result<Vec<Permission>, sqlx::Error> {
        let is_pg = self.is_postgres();
        let fields = super::permission_fields(is_pg);
        let fields_with_prefix = if is_pg {
            fields.replace("id, name, CAST(description", "p.id, p.name, CAST(p.description")
                  .replace("CAST(created_at", "CAST(p.created_at")
                  .replace("CAST(updated_at", "CAST(p.updated_at")
        } else {
            "p.*".to_string()
        };

        sqlx::query_as::<_, Permission>(
            &replace_placeholders(&format!("SELECT {} FROM permissions p
             JOIN role_permissions rp ON p.id = rp.permission_id
             WHERE rp.role_id = ?", fields_with_prefix), is_pg),
        )
        .bind(role_id)
        .fetch_all(&self.pool)
        .await
    }


    pub async fn get_role_count_for_permission(&self, permission_id: &str) -> Result<i64, sqlx::Error> {
        let is_pg = self.is_postgres();
        sqlx::query_scalar(&replace_placeholders("SELECT COUNT(*) FROM role_permissions WHERE permission_id = ?", is_pg))
            .bind(permission_id)
            .fetch_one(&self.pool)
            .await
    }
}
