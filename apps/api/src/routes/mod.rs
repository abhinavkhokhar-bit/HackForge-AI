//! API route definitions and router construction.

pub mod health;
pub mod me;

use crate::auth::{require_auth, AuthService};
use crate::config::AppConfig;
use axum::http::{header, Method};
use axum::routing::get;
use axum::Router;
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

/// Builds the primary Axum router for the application with separate public and protected routes.
pub fn create_router(
    config: &AppConfig,
    pool: Option<PgPool>,
    auth_service: Arc<AuthService>,
) -> Router {
    let allowed_origin = config
        .web_origin
        .parse::<axum::http::HeaderValue>()
        .unwrap_or_else(|_| axum::http::HeaderValue::from_static("http://localhost:3000"));

    let cors = CorsLayer::new()
        .allow_origin(allowed_origin)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT]);

    // Public routes (unauthenticated)
    let public_routes = Router::new().route("/api/v1/health", get(health::get_health));

    // Protected routes (guarded by require_auth middleware)
    let protected_routes = if let Some(pg_pool) = pool {
        Router::new()
            .route(
                "/api/v1/me",
                get(me::get_me).patch(me::patch_me).put(me::put_me),
            )
            .route(
                "/api/v1/profile",
                get(me::get_me).patch(me::patch_me).put(me::put_me),
            )
            .with_state(pg_pool)
            .layer(axum::middleware::from_fn_with_state(
                auth_service.clone(),
                require_auth,
            ))
    } else {
        Router::new()
    };

    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}
