//! Administrative endpoints for opportunity curation, lifecycle management, and evidence attachment.

use crate::auth::AdminUser;
use crate::db::opportunity_repo;
use crate::error::ApiError;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use domain::{
    CreateEvidenceRequest, CreateOpportunityRequest, CreateSourceRequest, OpportunityStatus,
    UpdateOpportunityRequest,
};
use sqlx::PgPool;
use uuid::Uuid;

/// POST /api/v1/admin/opportunities
///
/// Creates a new curated opportunity record. Requires administrative authority.
pub async fn admin_create(
    State(pool): State<PgPool>,
    admin: AdminUser,
    Json(payload): Json<CreateOpportunityRequest>,
) -> Result<impl IntoResponse, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let curator_name = admin
        .0
        .email
        .as_deref()
        .unwrap_or("Admin Curator");

    let created = opportunity_repo::admin_create_opportunity(&pool, &admin.identity(), &payload, curator_name).await?;

    Ok((StatusCode::CREATED, Json(created)))
}

/// POST /api/v1/admin/opportunities/:id/publish
///
/// Transitions an opportunity to 'published' status, making it discoverable to the public catalog.
pub async fn admin_publish(
    State(pool): State<PgPool>,
    admin: AdminUser,
    Path(opportunity_id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    let updated =
        opportunity_repo::admin_set_status(&pool, &admin.identity(), opportunity_id, OpportunityStatus::Published)
            .await?;

    match updated {
        Some(opp) => Ok((StatusCode::OK, Json(opp))),
        None => Err(ApiError::NotFound("Opportunity not found.".to_string())),
    }
}

/// POST /api/v1/admin/opportunities/:id/archive
///
/// Transitions an opportunity to 'archived' status, safely removing it from the public catalog.
pub async fn admin_archive(
    State(pool): State<PgPool>,
    admin: AdminUser,
    Path(opportunity_id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    let updated =
        opportunity_repo::admin_set_status(&pool, &admin.identity(), opportunity_id, OpportunityStatus::Archived)
            .await?;

    match updated {
        Some(opp) => Ok((StatusCode::OK, Json(opp))),
        None => Err(ApiError::NotFound("Opportunity not found.".to_string())),
    }
}

/// POST /api/v1/admin/opportunities/:id/sources
///
/// Attaches a verified official source record to an opportunity.
pub async fn admin_add_source(
    State(pool): State<PgPool>,
    admin: AdminUser,
    Path(opportunity_id): Path<Uuid>,
    Json(payload): Json<CreateSourceRequest>,
) -> Result<impl IntoResponse, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let source = opportunity_repo::admin_add_source(&pool, &admin.identity(), opportunity_id, &payload).await?;
    Ok((StatusCode::CREATED, Json(source)))
}

/// POST /api/v1/admin/opportunities/:id/evidence
///
/// Attaches requirement evidence linking a rule or claim to an official source.
pub async fn admin_add_evidence(
    State(pool): State<PgPool>,
    admin: AdminUser,
    Path(opportunity_id): Path<Uuid>,
    Json(payload): Json<CreateEvidenceRequest>,
) -> Result<impl IntoResponse, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let evidence = opportunity_repo::admin_add_evidence(&pool, &admin.identity(), opportunity_id, &payload).await?;
    Ok((StatusCode::CREATED, Json(evidence)))
}
