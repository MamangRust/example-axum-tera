-- Seed data for roles and permissions

-- Insert roles
INSERT OR IGNORE INTO
    roles (
        id,
        name,
        description,
        created_at
    )
VALUES (
        'role_admin',
        'admin',
        'Administrator with full access',
        datetime ('now')
    ),
    (
        'role_user',
        'user',
        'Regular user',
        datetime ('now')
    ),
    (
        'role_moderator',
        'moderator',
        'Content moderator',
        datetime ('now')
    );

-- Insert permissions
INSERT OR IGNORE INTO
    permissions (
        id,
        name,
        description,
        created_at
    )
VALUES (
        'perm_users_read',
        'users:read',
        'Read users',
        datetime ('now')
    ),
    (
        'perm_users_write',
        'users:write',
        'Write/update users',
        datetime ('now')
    ),
    (
        'perm_users_delete',
        'users:delete',
        'Delete users',
        datetime ('now')
    ),
    (
        'perm_content_read',
        'content:read',
        'Read content',
        datetime ('now')
    ),
    (
        'perm_content_write',
        'content:write',
        'Write content',
        datetime ('now')
    ),
    (
        'perm_content_moderate',
        'content:moderate',
        'Moderate content',
        datetime ('now')
    ),
    (
        'perm_roles_read',
        'roles:read',
        'Read roles',
        datetime ('now')
    ),
    (
        'perm_permissions_read',
        'permissions:read',
        'Read permissions',
        datetime ('now')
    );

-- Assign permissions to admin role (all permissions)
INSERT OR IGNORE INTO
    role_permissions (role_id, permission_id)
VALUES (
        'role_admin',
        'perm_users_read'
    ),
    (
        'role_admin',
        'perm_users_write'
    ),
    (
        'role_admin',
        'perm_users_delete'
    ),
    (
        'role_admin',
        'perm_content_read'
    ),
    (
        'role_admin',
        'perm_content_write'
    ),
    (
        'role_admin',
        'perm_content_moderate'
    ),
    (
        'role_admin',
        'perm_roles_read'
    ),
    (
        'role_admin',
        'perm_permissions_read'
    );

-- Assign permissions to user role (read only)
INSERT OR IGNORE INTO
    role_permissions (role_id, permission_id)
VALUES (
        'role_user',
        'perm_users_read'
    ),
    (
        'role_user',
        'perm_content_read'
    ),
    (
        'role_user',
        'perm_content_write'
    );

-- Assign permissions to moderator role
INSERT OR IGNORE INTO
    role_permissions (role_id, permission_id)
VALUES (
        'role_moderator',
        'perm_content_read'
    ),
    (
        'role_moderator',
        'perm_content_moderate'
    );

INSERT
OR IGNORE INTO users (
    id,
    username,
    email,
    password_hash,
    created_at,
    updated_at
)
VALUES (
        '77777777-7777-7777-7777-777777777777',
        'admin',
        'admin@example.com',
        '$2b$12$ZtC1A7dPUnM9P7GFeF2U0OabfN5hZ0ZK2pPjYtqlyF3Z8vKz3B/0S', -- bcrypt("admin123")
        DATETIME ('now'),
        DATETIME ('now')
    );

INSERT
OR IGNORE INTO user_roles (user_id, role_id)
VALUES (
        '77777777-7777-7777-7777-777777777777',
        'role_admin'
    );