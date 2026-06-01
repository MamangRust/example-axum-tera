mod user;
mod session;
mod role;
mod permission;

pub use user::UserRepository;
pub use session::SessionRepository;
pub use role::RoleRepository;
pub use permission::PermissionRepository;


/// Helper to handle different placeholder styles between SQLite (?) and Postgres ($1, $2, ...)
pub fn replace_placeholders(sql: &str, is_postgres: bool) -> String {
    if !is_postgres {
        return sql.to_string();
    }

    let mut result = String::new();
    let mut i = 1;
    let mut last_end = 0;

    for (start, _) in sql.match_indices('?') {
        result.push_str(&sql[last_end..start]);
        result.push('$');
        result.push_str(&i.to_string());
        i += 1;
        last_end = start + 1;
    }

    result.push_str(&sql[last_end..]);
    result.replace("DATETIME", "TIMESTAMP").replace("datetime", "timestamp")
}

pub fn user_fields(is_pg: bool) -> String {
    if is_pg {
        "id, username, email, password_hash, CAST(created_at AS TEXT) as created_at, CAST(updated_at AS TEXT) as updated_at".to_string()
    } else {
        "id, username, email, password_hash, created_at, updated_at".to_string()
    }
}

pub fn session_fields(is_pg: bool) -> String {
    if is_pg {
        "id, user_id, token, CAST(expires_at AS TEXT) as expires_at, CAST(created_at AS TEXT) as created_at".to_string()
    } else {
        "id, user_id, token, expires_at, created_at".to_string()
    }
}

pub fn role_fields(is_pg: bool) -> String {
    if is_pg {
        // Use COALESCE to avoid NULL type issues with Any driver
        "id, name, COALESCE(description, '') as description, CAST(created_at AS TEXT) as created_at".to_string()
    } else {
        "id, name, description, created_at".to_string()
    }
}

pub fn permission_fields(is_pg: bool) -> String {
    if is_pg {
        // Use COALESCE to avoid NULL type issues with Any driver
        "id, name, COALESCE(description, '') as description, CAST(created_at AS TEXT) as created_at, CAST(updated_at AS TEXT) as updated_at".to_string()
    } else {
        "id, name, description, created_at, updated_at".to_string()
    }
}
