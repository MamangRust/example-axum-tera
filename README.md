# Example Role-Based Session Authentication - Axum + SQLx SQLite

A highly secure, production-ready, and fully observable **Session-Based Authentication & RBAC (Role-Based Access Control) Platform** built in **Rust** (Edition 2021). Architected following Clean Architecture principles, it provides robust token-based session management, fine-grained hierarchical permissions, and sub-millisecond database queries utilizing compile-time type-checked **SQLx** with **SQLite**.

Exposing a unified **REST API Edge Gateway** built on **Axum** and secured via **axum-csrf**, it integrates automatic session lifecycle tracking, secure Bcrypt password hashing, and configurable environment-driven database seeding.

---

## Key Features

| Component | Capabilities |
| :--- | :--- |
| **Authentication Edge** | Secure registration, credential validation, stateless/stateful session checks, token-based requests, self-profile resolution (`GetMe`), and instant session revocation. |
| **Session Lifecycle** | Cryptographically secure 32-byte session token generation, sliding/fixed expiration timers (7-day default), and database-level session revocation. |
| **Granular RBAC Matrix** | Dynamically configurable roles and fine-grained permissions system (e.g., `users:read`, `users:write`, `users:delete`) mapped via junction tables. |
| **Automatic DB Migration** | Auto-executing initialization schema (`migrations/init.sql`) on startup for seamless, error-free database bootstrap. |
| **Seeding Automation** | Highly robust, idempotent, environment-driven database seeding (`ENABLE_SEEDER=true`) using `seed/seed_data.sql` with `INSERT OR IGNORE` resilience. |
| **CSRF Shielding** | Anti-Cross-Site Request Forgery middleware integration utilizing `axum-csrf` to protect form-submits and state-changing endpoints. |
| **Robust Observability** | Configured structured logger (`tracing-subscriber`), logging pipeline tracing, and explicit `tracing::warn!` signals for security-sensitive operations. |

---

## Architecture Overview

The system implements a classic **Clean Architecture Layer** (Handler → Service/Repository) to guarantee separation of concerns.

```mermaid
graph TB
    classDef client fill:#0f172a,stroke:#38bdf8,color:#e0f2fe,stroke-width:2px,font-weight:bold
    classDef gateway fill:#1e293b,stroke:#22d3ee,color:#cffafe,stroke-width:2px,font-weight:bold
    classDef domain fill:#1e1b4b,stroke:#818cf8,color:#e0e7ff,stroke-width:1.5px
    classDef infra fill:#172554,stroke:#60a5fa,color:#dbeafe,stroke-width:1.5px

    Client["Client Applications<br/>(Browsers / Postman / curl)"]:::client

    subgraph APIEdge["Axum API Edge Gateway"]
        direction LR
        Router["Axum Router<br/>/api/auth/*, /api/admin/*"]
        CSRF["CSRF Layer<br/>axum-csrf token check"]
        AuthMW["SessionAuth Middleware<br/>Bearer Token Validation"]
    end
    class APIEdge gateway

    Client --> Ingress["HTTP Request"]
    Ingress --> Router
    Router --> CSRF
    CSRF --> AuthMW

    subgraph ServiceLayer["Core Domain Logic (AppState)"]
        direction TB
        AuthService["Auth Service<br/>Credentials, Bcrypt"]
        UserService["User Service<br/>User Management"]
        RoleService["Role & Permission Service<br/>RBAC Evaluations"]
    end
    class ServiceLayer domain

    AuthMW -->|"Injected AuthUser"| ServiceLayer

    subgraph DataAccess["Data Access & Caching"]
        direction LR
        UserRepo["User Repository"]
        SessionRepo["Session Repository"]
        RoleRepo["Role Repository"]
        PermRepo["Permission Repository"]
        POOL[("SQLite pool<br/>auth_system.db")]
    end
    class DataAccess infra

    ServiceLayer --> DataAccess
    UserRepo --> POOL
    SessionRepo --> POOL
    RoleRepo --> POOL
    PermRepo --> POOL
```

---

## Project Structure

Every logical business component is mapped as a decoupled submodule following structured clean architecture rules.

```mermaid
graph TB
    classDef handler fill:#1e3a5f,stroke:#7dd3fc,color:#e0f2fe,stroke-width:1.5px
    classDef service fill:#1e1b4b,stroke:#a78bfa,color:#ede9fe,stroke-width:1.5px
    classDef repo fill:#172554,stroke:#60a5fa,color:#dbeafe,stroke-width:1.5px

    subgraph Application["src/"]
        direction TB

        CMD["main.rs<br/>Entry Point"]

        subgraph Core["Architecture Layer"]
            direction TB
            CONFIG["config.rs<br/>Environment Setup"]:::handler
            MIDDLEWARE["middleware.rs<br/>Session Validation"]:::handler
            HANDLERS["handlers/<br/>Request Handlers"]:::handler
            SVCS["services/<br/>Domain Services"]:::service
            REPOS["repositories/<br/>Data Access Layer"]:::repo
            MODELS["models/<br/>Database Entity Models"]:::repo
        end

        CMD --> CONFIG
        CMD --> MIDDLEWARE
        MIDDLEWARE --> HANDLERS
        HANDLERS --> SVCS
        SVCS --> REPOS
        REPOS --> MODELS
    end
```

---

## Data & Event Flow

### Synchronous Flow (Authentication & Session Validation)

All REST API requests targeting protected endpoints require a valid session Bearer Token. The `SessionAuth` middleware intercepts the request, checks the token against the database, validates the expiration date, and injects the authenticated context.

```mermaid
sequenceDiagram
    autonumber
    participant C as Client
    participant MW as Session Middleware
    participant H as Handler
    participant R as Repository
    participant DB as SQLite DB

    C->>MW: REST Request + Authorization Header (Bearer Token)
    MW->>MW: Extract Token from Header
    alt Token Missing
        MW-->>C: 401 Unauthorized (Missing Token)
    else Token Present
        MW->>R: get_by_token(token)
        R->>DB: Query Session + Expiry Join
        DB-->>R: SQLite Session Row
        R-->>MW: Session Data
        alt Token Expired or Invalid
            MW-->>C: 401 Unauthorized (Session Expired/Invalid)
        else Session Valid
            MW->>MW: Inject AuthUser in request Extensions
            MW->>H: Delegate request to Handler
            H->>H: Check User Permissions / Roles
            alt Insufficient Permissions
                H-->>C: 403 Forbidden
            else Permitted
                H-->>C: 200 OK + JSON Response payload
            end
        end
    end
```

---

## Technology Stack

| Category | Selected Technologies | Purpose |
| :--- | :--- | :--- |
| **Language** | Rust (Edition 2021) | Safe, type-safe, ultra-high-performance compiled execution. |
| **Web Server** | Axum v0.7.9 | High-throughput web router built on Tokio & Tower. |
| **Asynchronous Engine**| Tokio | Fully multi-threaded asynchronous task runtime. |
| **Database Engine** | SQLite (v3) | Low-overhead, serverless ACID relational database storage. |
| **Database ORM** | SQLx v0.8.6 | Type-safe compile-time checked SQL query execution. |
| **Security/Hashing** | Bcrypt v0.15 | Industry-standard password hashing algorithm (Cost Factor 12). |
| **CSRF Protection** | axum-csrf v0.10 | Cryptographic double-submit cookie token shield. |
| **Structured Logging** | tracing & tracing-subscriber | Production structured logging pipeline. |

---

## Getting Started

### Prerequisites

Ensure the following are installed:
*   [Rust Toolchain](https://rustup.rs/) (Stable v1.75+)
*   SQLite3 CLI (optional, for manual DB inspections)

### 1. Configure the Environment

Create a `.env` file in the root directory:
```env
DATABASE_URL=sqlite://auth_system.db
PORT=5000
CSRF_SECRET=this_is_a_very_long_and_secure_csrf_secret_key_that_is_exactly_64
ENABLE_SEEDER=true
```

### 2. Run Compilation & Verification

Compile and verify the application:
```bash
cargo check
```

### 3. Run the Server

Start the application with environment-driven debug logs enabled:
```bash
RUST_LOG=debug cargo run
```

On start, if `ENABLE_SEEDER=true` is set, a noticeable warning log will appear:
```log
 WARN example_auth_session_axum: ENABLE_SEEDER is true! Running database seeder...
 INFO example_auth_session_axum: Database seeded successfully!
 INFO example_auth_session_axum: listening on 127.0.0.1:5000
```

---

## API Endpoints Reference

### Authentication Endpoints

#### User Registration
*   **Method / Route**: `POST /api/auth/register`
*   **Payload**:
    ```json
    {
      "username": "john",
      "email": "john@example.com",
      "password": "mypassword"
    }
    ```
*   **Response**:
    ```json
    {
      "token": "79b4e3f8...",
      "user": {
        "id": "uuid-v4-string",
        "username": "john",
        "email": "john@example.com",
        "created_at": "2026-06-01T02:00:00Z"
      }
    }
    ```

#### User Login
*   **Method / Route**: `POST /api/auth/login`
*   **Payload**:
    ```json
    {
      "username": "john",
      "password": "mypassword"
    }
    ```

#### Session Self Resolution (GetMe)
*   **Method / Route**: `GET /api/auth/me`
*   **Header**: `Authorization: Bearer <session_token>`

#### User Logout
*   **Method / Route**: `POST /api/auth/logout`
*   **Header**: `Authorization: Bearer <session_token>`

### Protected Administration

#### List All Users (Requires `users:read` Permission)
*   **Method / Route**: `GET /api/admin/users`
*   **Header**: `Authorization: Bearer <admin_session_token>`

---

## Port Registry

| Service/Portal | Port / Target Configuration |
| :--- | :--- |
| **REST Application Host** | `http://127.0.0.1:5000` |
| **SQLite Connection URL** | `sqlite://auth_system.db` |

---

## License

This project is licensed under the MIT License.

---

<p align="center">
  Built with Rust, Axum, SQLx, and a passion for production-grade security architectures.
</p>
