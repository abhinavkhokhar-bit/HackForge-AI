//! # Database Connection and Transaction Management
//!
//! Provides connection pooling, migration execution, and transaction-local identity propagation
//! for PostgreSQL with Row-Level Security (RLS) enforcement.

pub mod eligibility_repo;
pub mod execution_repo;
pub mod matching_repo;
pub mod opportunity_repo;
pub mod profile_repo;
pub mod strategy_repo;

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{PgPool, Postgres, Transaction};
use std::str::FromStr;
use std::time::Duration;
use uuid::Uuid;

/// Database layer errors with safe masking of internal database connection details.
#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("Database connection failed: {0}")]
    ConnectionError(String),

    #[error("Database query execution failed")]
    QueryError,

    #[error("Database transaction error")]
    TransactionError,

    #[error("Database migration failed: {0}")]
    MigrationError(String),
}

/// Creates a tuned PostgreSQL connection pool.
///
/// Limits maximum connections, acquires timeouts, and sets keepalive durations.
pub async fn create_pool(
    database_url: &str,
    max_connections: u32,
    timeout_seconds: u64,
) -> Result<PgPool, DbError> {
    let connect_options = PgConnectOptions::from_str(database_url)
        .map_err(|e| DbError::ConnectionError(format!("Invalid connection string: {e}")))?;

    PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(timeout_seconds))
        .idle_timeout(Duration::from_secs(600))
        .connect_with(connect_options)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to connect to PostgreSQL connection pool");
            DbError::ConnectionError("Unable to establish connection to database pool".to_string())
        })
}

/// Runs pending SQL migrations from the `migrations/` directory against the database.
pub async fn run_migrations(pool: &PgPool) -> Result<(), DbError> {
    sqlx::migrate!("./migrations").run(pool).await.map_err(|e| {
        tracing::error!(error = %e, "Database migration runner failed");
        DbError::MigrationError(e.to_string())
    })
}

/// Applies transaction-local identity settings for PostgreSQL RLS.
///
/// 1. Switches local role to `authenticated`.
/// 2. Sets `request.jwt.claim.sub` to the verified user's UUID with `is_local = true`.
///
/// The `is_local = true` flag guarantees that the identity setting is discarded
/// automatically when the transaction commits or rolls back, preventing residual
/// identity leakage across pooled connections.
/// Applies transaction-local identity settings for PostgreSQL RLS.
///
/// 1. Switches local role to `authenticated`.
/// 2. Sets `request.jwt.claim.sub` to the verified user's UUID with `is_local = true`.
/// 3. Sets `request.jwt.claim.role` to `authenticated` with `is_local = true`.
///
/// The `is_local = true` flag guarantees that the identity setting is discarded
/// automatically when the transaction commits or rolls back, preventing residual
/// identity leakage across pooled connections.
pub async fn set_transaction_identity(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
) -> Result<(), DbError> {
    // Switch to authenticated role for RLS policy evaluation
    sqlx::query("SET LOCAL ROLE authenticated")
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to SET LOCAL ROLE authenticated in transaction");
            DbError::TransactionError
        })?;

    // Set transaction-local sub claim (3rd argument = true for is_local)
    sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
        .bind(user_id.to_string())
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to set transaction-local request.jwt.claim.sub");
            DbError::TransactionError
        })?;

    // Explicitly set transaction-local role to authenticated (preventing admin marker inheritance)
    sqlx::query("SELECT set_config('request.jwt.claim.role', 'authenticated', true)")
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to set transaction-local request.jwt.claim.role for authenticated user");
            DbError::TransactionError
        })?;

    Ok(())
}

/// Applies transaction-local role settings for anonymous public operations.
///
/// 1. Switches local role to `anon`.
/// 2. Explicitly clears `request.jwt.claim.sub`.
/// 3. Sets `request.jwt.claim.role` to `anon`.
///
/// The settings are automatically discarded upon transaction commit or rollback.
pub async fn set_anonymous_transaction_identity(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<(), DbError> {
    sqlx::query("SET LOCAL ROLE anon")
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to SET LOCAL ROLE anon in transaction");
            DbError::TransactionError
        })?;

    sqlx::query("SELECT set_config('request.jwt.claim.sub', '', true)")
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to clear request.jwt.claim.sub in anon transaction");
            DbError::TransactionError
        })?;

    sqlx::query("SELECT set_config('request.jwt.claim.role', 'anon', true)")
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to set request.jwt.claim.role to anon");
            DbError::TransactionError
        })?;

    Ok(())
}

/// Applies transaction-local admin identity and privilege context.
///
/// 1. Ensures the transaction role is `hackforge_backend`.
/// 2. Sets `request.jwt.claim.sub` to the verified administrator's UUID with `is_local = true`.
/// 3. Sets `request.jwt.claim.role` to `admin` with `is_local = true`.
///
/// Required by PostgreSQL RLS policy `admin_manage_*` via `public.is_admin_transaction()`.
/// All settings are discarded automatically on transaction commit or rollback.
///
/// Constrained by `AdminIdentity` proof token; restricted to `pub(crate)` visibility.
pub(crate) async fn set_admin_transaction_identity(
    tx: &mut Transaction<'_, Postgres>,
    admin: &crate::auth::AdminIdentity,
) -> Result<(), DbError> {
    sqlx::query("SET LOCAL ROLE hackforge_backend")
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to SET LOCAL ROLE hackforge_backend in admin transaction");
            DbError::TransactionError
        })?;

    sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
        .bind(admin.id().to_string())
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to set transaction-local request.jwt.claim.sub for admin");
            DbError::TransactionError
        })?;

    sqlx::query("SELECT set_config('request.jwt.claim.role', 'admin', true)")
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Failed to set transaction-local request.jwt.claim.role for admin");
            DbError::TransactionError
        })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_error_does_not_leak_internals() {
        let err = DbError::QueryError;
        assert_eq!(err.to_string(), "Database query execution failed");
        assert!(!err.to_string().contains("password"));
        assert!(!err.to_string().contains("postgres://"));
    }
}
