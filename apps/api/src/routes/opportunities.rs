//! Public opportunity discovery and detail endpoints.

use crate::auth::{AdminIdentity, AuthUser};
use crate::db::opportunity_repo;
use crate::error::ApiError;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use domain::{OpportunityDetail, OpportunityListQuery, OpportunitySummary};
use serde::Serialize;
use sqlx::PgPool;

/// Paginated opportunity collection response structure.
#[derive(Debug, Serialize)]
pub struct PaginatedOpportunitiesResponse {
    pub data: Vec<OpportunitySummary>,
    pub pagination: PaginationMetadata,
}

#[derive(Debug, Serialize)]
pub struct PaginationMetadata {
    pub page: u64,
    pub page_size: u64,
    pub total_records: u64,
    pub total_pages: u64,
}

/// GET /api/v1/opportunities
///
/// Discovers and searches publicly visible opportunities.
/// Respects pagination, category, format, and technology filters.
pub async fn list_opportunities(
    State(pool): State<PgPool>,
    auth_user: Option<AuthUser>,
    Query(query): Query<OpportunityListQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let current_user_id = auth_user.map(|u| u.0.id);
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).clamp(1, 100);

    let (items, total_records) =
        opportunity_repo::list_public_opportunities(&pool, &query, current_user_id).await?;

    let total_pages = if total_records == 0 {
        1
    } else {
        (total_records + per_page - 1) / per_page
    };

    let response = PaginatedOpportunitiesResponse {
        data: items,
        pagination: PaginationMetadata {
            page,
            page_size: per_page,
            total_records,
            total_pages,
        },
    };

    Ok((StatusCode::OK, Json(response)))
}

/// GET /api/v1/opportunities/:id_or_slug
///
/// Fetches complete opportunity detail including sources and requirement evidence.
/// Only published/active/submission_closed opportunities are returned to the public.
pub async fn get_opportunity_detail(
    State(pool): State<PgPool>,
    auth_user: Option<AuthUser>,
    Path(id_or_slug): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let current_user_id = auth_user.as_ref().map(|u| u.0.id);
    let admin_identity = auth_user.as_ref().and_then(|u| AdminIdentity::from_authenticated_user(&u.0));

    let opp = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &id_or_slug,
        current_user_id,
        admin_identity.as_ref(),
    )
    .await?;

    match opp {
        Some(detail) => Ok((StatusCode::OK, Json(detail))),
        None => Err(ApiError::NotFound(
            "Opportunity not found or unavailable.".to_string(),
        )),
    }
}

/// GET /api/v1/opportunities/:id_or_slug/sources
///
/// Returns verified sources for an opportunity.
pub async fn get_opportunity_sources(
    State(pool): State<PgPool>,
    auth_user: Option<AuthUser>,
    Path(id_or_slug): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let current_user_id = auth_user.as_ref().map(|u| u.0.id);
    let admin_identity = auth_user.as_ref().and_then(|u| AdminIdentity::from_authenticated_user(&u.0));

    let opp = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &id_or_slug,
        current_user_id,
        admin_identity.as_ref(),
    )
    .await?;

    match opp {
        Some(detail) => Ok((StatusCode::OK, Json(detail.sources))),
        None => Err(ApiError::NotFound(
            "Opportunity not found or unavailable.".to_string(),
        )),
    }
}

/// GET /api/v1/opportunities/:id_or_slug/evidence
///
/// Returns requirement evidence for an opportunity.
pub async fn get_opportunity_evidence(
    State(pool): State<PgPool>,
    auth_user: Option<AuthUser>,
    Path(id_or_slug): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let current_user_id = auth_user.as_ref().map(|u| u.0.id);
    let admin_identity = auth_user.as_ref().and_then(|u| AdminIdentity::from_authenticated_user(&u.0));

    let opp = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &id_or_slug,
        current_user_id,
        admin_identity.as_ref(),
    )
    .await?;

    match opp {
        Some(detail) => Ok((StatusCode::OK, Json(detail.evidence))),
        None => Err(ApiError::NotFound(
            "Opportunity not found or unavailable.".to_string(),
        )),
    }
}
