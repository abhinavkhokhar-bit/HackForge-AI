//! Saved opportunity bookmark endpoints for authenticated users.

use crate::auth::AuthUser;
use crate::db::opportunity_repo;
use crate::error::ApiError;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use domain::SaveOpportunityRequest;
use sqlx::PgPool;
use uuid::Uuid;

/// GET /api/v1/me/saved-opportunities
///
/// Returns all opportunities saved by the authenticated user.
pub async fn list_saved(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
) -> Result<impl IntoResponse, ApiError> {
    let items = opportunity_repo::list_saved_opportunities(&pool, auth_user.0.id).await?;
    Ok((StatusCode::OK, Json(items)))
}

/// POST /api/v1/me/saved-opportunities
///
/// Saves an opportunity to the user's workspace.
pub async fn save_opportunity(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Json(payload): Json<SaveOpportunityRequest>,
) -> Result<impl IntoResponse, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let opp_id = payload.opportunity_id.ok_or_else(|| {
        ApiError::Validation("Missing 'opportunity_id' field in request body.".to_string())
    })?;

    let saved = opportunity_repo::save_opportunity(
        &pool,
        auth_user.0.id,
        opp_id,
        payload.notes,
        payload.priority,
    )
    .await?;

    Ok((StatusCode::CREATED, Json(saved)))
}

/// DELETE /api/v1/me/saved-opportunities/:opportunity_id
///
/// Removes a saved opportunity bookmark.
pub async fn delete_saved(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Path(opportunity_id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    let deleted =
        opportunity_repo::remove_saved_opportunity(&pool, auth_user.0.id, opportunity_id).await?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound(
            "Saved opportunity bookmark not found.".to_string(),
        ))
    }
}

/// POST /api/v1/opportunities/:id/save (Alias)
pub async fn save_by_path_id(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Path(opportunity_id): Path<Uuid>,
    Json(payload): Json<Option<SaveOpportunityRequest>>,
) -> Result<impl IntoResponse, ApiError> {
    let req = payload.unwrap_or_default();
    req.validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let saved = opportunity_repo::save_opportunity(
        &pool,
        auth_user.0.id,
        opportunity_id,
        req.notes,
        req.priority,
    )
    .await?;

    Ok((StatusCode::CREATED, Json(saved)))
}

/// DELETE /api/v1/opportunities/:id/save (Alias)
pub async fn delete_by_path_id(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Path(opportunity_id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    delete_saved(State(pool), auth_user, Path(opportunity_id)).await
}
