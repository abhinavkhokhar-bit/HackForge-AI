//! Liveness and health endpoints.

use axum::response::IntoResponse;
use axum::Json;
use domain::ServiceHealth;

/// GET /api/v1/health
///
/// Returns application liveness status without exposing internal configuration,
/// database credentials, or environment details.
pub async fn get_health() -> impl IntoResponse {
    Json(ServiceHealth::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_health_handler() {
        let response = get_health().await;
        let Json(health) = response;
        assert_eq!(health.status, "ok");
        assert_eq!(health.service, "hackforge-api");
    }
}
