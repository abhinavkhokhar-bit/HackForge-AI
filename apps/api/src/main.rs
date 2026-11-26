//! # HackForge AI — Backend API Server
//!
//! Entry point for the HackForge AI backend service.

mod auth;
mod config;
pub mod db;
mod error;
mod routes;

use auth::AuthService;
use config::AppConfig;
use routes::create_router;
use std::process::ExitCode;
use std::sync::Arc;
use tokio::signal;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> ExitCode {
    // Initialize structured logging via tracing
    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,hackforge_api=debug,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Initializing HackForge AI API Server...");

    // Load and validate configuration from environment
    let config = match AppConfig::from_env() {
        Ok(cfg) => cfg,
        Err(err) => {
            tracing::error!(error = %err, "Configuration validation failed at startup");
            return ExitCode::FAILURE;
        }
    };

    let bind_addr = config.socket_addr();
    tracing::info!(
        env = %config.env.as_str(),
        address = %bind_addr,
        web_origin = %config.web_origin,
        "Configuration validated successfully"
    );

    // Initialize authentication service
    let auth_service = match AuthService::from_config(&config) {
        Ok(svc) => svc,
        Err(err) => {
            tracing::error!(error = %err, "Failed to initialize AuthService");
            return ExitCode::FAILURE;
        }
    };

    // Initialize database pool if configured
    let pool = if let Some(ref db_url) = config.database_url {
        match db::create_pool(
            db_url,
            config.database_max_connections,
            config.database_timeout_seconds,
        )
        .await
        {
            Ok(p) => {
                tracing::info!("PostgreSQL connection pool established");
                Some(p)
            }
            Err(err) => {
                tracing::error!(error = %err, "Failed to initialize PostgreSQL pool");
                return ExitCode::FAILURE;
            }
        }
    } else {
        tracing::warn!("No DATABASE_URL configured; running without database persistence");
        None
    };

    let app = create_router(&config, pool, Arc::new(auth_service));

    // Bind TCP listener
    let listener = match tokio::net::TcpListener::bind(bind_addr).await {
        Ok(l) => l,
        Err(err) => {
            tracing::error!(error = %err, address = %bind_addr, "Failed to bind TCP listener");
            return ExitCode::FAILURE;
        }
    };

    tracing::info!(address = %bind_addr, "Server listening for connections");

    // Run Axum server with graceful shutdown
    if let Err(err) = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        tracing::error!(error = %err, "Server encountered fatal error");
        return ExitCode::FAILURE;
    }

    tracing::info!("Server shut down gracefully");
    ExitCode::SUCCESS
}

/// Graceful shutdown listener responding to Ctrl+C and SIGTERM.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(err) = signal::ctrl_c().await {
            tracing::error!(error = %err, "Failed to listen for Ctrl+C signal");
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match signal::unix::signal(signal::unix::SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(err) => {
                tracing::error!(error = %err, "Failed to install SIGTERM signal handler");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("Received Ctrl+C signal, initiating graceful shutdown...");
        }
        _ = terminate => {
            tracing::info!("Received SIGTERM signal, initiating graceful shutdown...");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt; // for `oneshot`

    #[tokio::test]
    async fn test_health_endpoint() {
        let config = AppConfig::default();
        let auth_service = Arc::new(AuthService::new_symmetric(
            "test_secret_for_health_check_unit_testing",
            &config.supabase_jwt_issuer,
            &config.supabase_jwt_audience,
        ));
        let app = create_router(&config, None, auth_service);

        let request = Request::builder()
            .uri("/api/v1/health")
            .method("GET")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body_json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

        assert_eq!(body_json["status"], "ok");
        assert_eq!(body_json["service"], "hackforge-api");
    }
}
