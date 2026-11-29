//! API route definitions and router construction.

pub mod admin_opportunities;
pub mod execution;
pub mod health;
pub mod me;
pub mod opportunities;
pub mod saved_opportunities;

use crate::auth::{require_auth, AuthService};
use crate::config::AppConfig;
use axum::http::{header, Method};
use axum::routing::{delete, get, patch, post};
use axum::Router;
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

/// Builds the primary Axum router for the application with separate public, protected, and admin routes.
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

    // Public health route
    let base_public_routes = Router::new().route("/api/v1/health", get(health::get_health));

    let router = if let Some(pg_pool) = pool {
        // Public opportunity catalog routes (with database pool)
        let public_catalog_routes = Router::new()
            .route(
                "/api/v1/opportunities",
                get(opportunities::list_opportunities),
            )
            .route(
                "/api/v1/opportunities/:id",
                get(opportunities::get_opportunity_detail),
            )
            .route(
                "/api/v1/opportunities/:id/sources",
                get(opportunities::get_opportunity_sources),
            )
            .route(
                "/api/v1/opportunities/:id/evidence",
                get(opportunities::get_opportunity_evidence),
            )
            .with_state(pg_pool.clone());

        // Protected user routes (guarded by require_auth middleware)
        let protected_user_routes = Router::new()
            .route(
                "/api/v1/me",
                get(me::get_me).patch(me::patch_me).put(me::put_me),
            )
            .route(
                "/api/v1/profile",
                get(me::get_me).patch(me::patch_me).put(me::put_me),
            )
            .route(
                "/api/v1/me/saved-opportunities",
                get(saved_opportunities::list_saved).post(saved_opportunities::save_opportunity),
            )
            .route(
                "/api/v1/me/saved-opportunities/:opportunity_id",
                delete(saved_opportunities::delete_saved),
            )
            .route(
                "/api/v1/opportunities/:id/save",
                post(saved_opportunities::save_by_path_id)
                    .delete(saved_opportunities::delete_by_path_id),
            )
            .route(
                "/api/v1/opportunities/:id/eligibility-assessment",
                post(opportunities::assess_eligibility).get(opportunities::get_eligibility_assessment),
            )
            .route(
                "/api/v1/opportunities/:id/match",
                post(opportunities::evaluate_opportunity_match)
                    .get(opportunities::get_opportunity_match),
            )
            .route(
                "/api/v1/opportunities/:id/strategy",
                post(opportunities::generate_opportunity_strategy)
                    .get(opportunities::get_opportunity_strategy),
            )
            .route("/api/v1/strategies/:id", get(opportunities::get_strategy_by_id))
            .route("/api/v1/matches", get(opportunities::list_user_matches))
            .route(
                "/api/v1/opportunities/:id/execution-plans",
                post(execution::create_or_initialize_plan),
            )
            .route(
                "/api/v1/opportunities/:id/execution-plan",
                get(execution::get_opportunity_plan),
            )
            .route(
                "/api/v1/me/execution-plans",
                get(execution::list_user_plans),
            )
            .route(
                "/api/v1/execution-plans/:id",
                get(execution::get_plan_by_id)
                    .patch(execution::update_plan)
                    .delete(execution::delete_plan),
            )
            .route(
                "/api/v1/execution-plans/:id/milestones",
                post(execution::create_milestone),
            )
            .route(
                "/api/v1/execution-milestones/:id",
                patch(execution::update_milestone)
                    .delete(execution::delete_milestone),
            )
            .route(
                "/api/v1/execution-plans/:id/tasks",
                post(execution::create_task),
            )
            .route(
                "/api/v1/execution-tasks/:id",
                patch(execution::update_task)
                    .delete(execution::delete_task),
            )
            .route(
                "/api/v1/execution-plans/:id/progress",
                get(execution::get_plan_progress),
            )
            .with_state(pg_pool.clone())
            .layer(axum::middleware::from_fn_with_state(
                auth_service.clone(),
                require_auth,
            ));

        // Protected administrative routes (guarded by require_auth, handler checks AdminUser)
        let admin_routes = Router::new()
            .route(
                "/api/v1/admin/opportunities",
                post(admin_opportunities::admin_create),
            )
            .route(
                "/api/v1/admin/opportunities/:id/publish",
                post(admin_opportunities::admin_publish),
            )
            .route(
                "/api/v1/admin/opportunities/:id/archive",
                post(admin_opportunities::admin_archive),
            )
            .route(
                "/api/v1/admin/opportunities/:id/sources",
                post(admin_opportunities::admin_add_source),
            )
            .route(
                "/api/v1/admin/opportunities/:id/evidence",
                post(admin_opportunities::admin_add_evidence),
            )
            .with_state(pg_pool)
            .layer(axum::middleware::from_fn_with_state(
                auth_service,
                require_auth,
            ));

        base_public_routes
            .merge(public_catalog_routes)
            .merge(protected_user_routes)
            .merge(admin_routes)
    } else {
        base_public_routes
    };

    router.layer(cors).layer(TraceLayer::new_for_http())
}
