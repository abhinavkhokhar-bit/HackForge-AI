//! Public opportunity discovery and detail endpoints.

use crate::ai::GeminiStrategyClient;
use crate::auth::{AdminIdentity, AuthUser};
use crate::db::{
    eligibility_repo, matching_repo, opportunity_repo, profile_repo, set_transaction_identity,
    strategy_repo,
};
use crate::error::ApiError;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use chrono::Utc;
use domain::strategy::{generate_deterministic_strategy, GenerationMode};
use domain::{OpportunityDetail, OpportunityListQuery, OpportunitySummary};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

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

/// POST /api/v1/opportunities/:id_or_slug/eligibility-assessment
///
/// Runs deterministic, evidence-backed eligibility evaluation comparing the authenticated
/// competitor's profile against the opportunity's rules. Persists and returns the assessment.
pub async fn assess_eligibility(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Path(id_or_slug): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = auth_user.0.id;
    let admin_identity = AdminIdentity::from_authenticated_user(&auth_user.0);

    // 1. Resolve opportunity
    let opp = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &id_or_slug,
        Some(user_id),
        admin_identity.as_ref(),
    )
    .await?
    .ok_or_else(|| ApiError::NotFound("Opportunity not found or unavailable.".to_string()))?;

    // 2. Fetch user profile under transaction-scoped identity
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to start assessment transaction");
        ApiError::Internal
    })?;

    set_transaction_identity(&mut tx, user_id).await.map_err(|e| {
        tracing::error!(error = %e, "Failed to set transaction identity for assessment");
        ApiError::Internal
    })?;

    let profile = profile_repo::get_profile_by_user_id(&mut tx, user_id)
        .await?
        .ok_or_else(|| {
            ApiError::Validation(
                "Competitor profile must be configured before running an eligibility assessment. Please update your profile.".to_string(),
            )
        })?;

    // 3. Fetch rules and evidence
    let rules = eligibility_repo::get_rules_for_opportunity(&pool, opp.opportunity.id).await?;
    let evidence_map = eligibility_repo::get_evidence_for_opportunity_rules(&pool, opp.opportunity.id).await?;

    // 4. Deterministic evaluation in domain
    let now = Utc::now();
    let assessment = domain::eligibility::evaluate_assessment(
        user_id,
        opp.opportunity.id,
        &rules,
        &evidence_map,
        &profile,
        now,
    );

    // 5. Persist assessment
    eligibility_repo::save_assessment(&mut tx, &assessment).await?;
    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit assessment transaction");
        ApiError::Internal
    })?;

    Ok((StatusCode::OK, Json(assessment)))
}

/// GET /api/v1/opportunities/:id_or_slug/eligibility-assessment
///
/// Fetches existing persisted eligibility assessment for the authenticated user.
pub async fn get_eligibility_assessment(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Path(id_or_slug): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = auth_user.0.id;
    let admin_identity = AdminIdentity::from_authenticated_user(&auth_user.0);

    let opp = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &id_or_slug,
        Some(user_id),
        admin_identity.as_ref(),
    )
    .await?
    .ok_or_else(|| ApiError::NotFound("Opportunity not found or unavailable.".to_string()))?;

    let mut tx = pool.begin().await.map_err(|_| ApiError::Internal)?;
    set_transaction_identity(&mut tx, user_id).await.map_err(|_| ApiError::Internal)?;

    let assessment = eligibility_repo::get_assessment(&mut tx, user_id, opp.opportunity.id).await?;
    tx.commit().await.map_err(|_| ApiError::Internal)?;

    match assessment {
        Some(a) => Ok((StatusCode::OK, Json(a))),
        None => Err(ApiError::NotFound(
            "No eligibility assessment found for this opportunity. Run evaluation first.".to_string(),
        )),
    }
}

/// Query parameters for listing user match scores.
#[derive(Debug, serde::Deserialize)]
pub struct MatchesPaginationQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// POST /api/v1/opportunities/:id_or_slug/match
///
/// Evaluates the current authenticated user's profile against an opportunity and persists the result.
pub async fn evaluate_opportunity_match(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Path(id_or_slug): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = auth_user.0.id;
    let admin_identity = AdminIdentity::from_authenticated_user(&auth_user.0);

    // 1. Resolve opportunity
    let opp = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &id_or_slug,
        Some(user_id),
        admin_identity.as_ref(),
    )
    .await?
    .ok_or_else(|| ApiError::NotFound("Opportunity not found or unavailable.".to_string()))?;

    // 2. Start transaction with user identity
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to start match evaluation transaction");
        ApiError::Internal
    })?;

    set_transaction_identity(&mut tx, user_id).await.map_err(|e| {
        tracing::error!(error = %e, "Failed to set transaction identity for match");
        ApiError::Internal
    })?;

    // 3. Fetch user profile
    let profile = profile_repo::get_profile_by_user_id(&mut tx, user_id)
        .await?
        .ok_or_else(|| {
            ApiError::Validation(
                "Competitor profile must be configured before evaluating opportunity match. Please update your profile.".to_string(),
            )
        })?;

    // 4. Fetch opportunity rules and existing eligibility assessment
    let rules = eligibility_repo::get_rules_for_opportunity(&pool, opp.opportunity.id).await?;
    let assessment = eligibility_repo::get_assessment(&mut tx, user_id, opp.opportunity.id).await?;

    // 5. Evaluate deterministic match in domain
    let now = Utc::now();
    let match_score = domain::matching::evaluate_opportunity_match(
        user_id,
        &opp.opportunity,
        &rules,
        &profile,
        assessment.map(|a| a.status),
        now,
    );

    // 6. Persist match score
    matching_repo::save_match_score(&mut tx, &match_score).await?;

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit match score transaction");
        ApiError::Internal
    })?;

    Ok((StatusCode::OK, Json(match_score)))
}

/// GET /api/v1/opportunities/:id_or_slug/match
///
/// Fetches existing persisted match score for the authenticated user on this opportunity.
pub async fn get_opportunity_match(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Path(id_or_slug): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = auth_user.0.id;
    let admin_identity = AdminIdentity::from_authenticated_user(&auth_user.0);

    let opp = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &id_or_slug,
        Some(user_id),
        admin_identity.as_ref(),
    )
    .await?
    .ok_or_else(|| ApiError::NotFound("Opportunity not found or unavailable.".to_string()))?;

    let mut tx = pool.begin().await.map_err(|_| ApiError::Internal)?;
    set_transaction_identity(&mut tx, user_id).await.map_err(|_| ApiError::Internal)?;

    let score = matching_repo::get_match_score(&mut tx, user_id, opp.opportunity.id).await?;
    tx.commit().await.map_err(|_| ApiError::Internal)?;

    match score {
        Some(s) => Ok((StatusCode::OK, Json(s))),
        None => Err(ApiError::NotFound(
            "No match score found for this opportunity. Run match evaluation first.".to_string(),
        )),
    }
}

/// GET /api/v1/matches
///
/// Returns the authenticated user's ranked opportunity match scores with pagination.
pub async fn list_user_matches(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Query(query): Query<MatchesPaginationQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = auth_user.0.id;
    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let offset = query.offset.unwrap_or(0).max(0);

    let mut tx = pool.begin().await.map_err(|_| ApiError::Internal)?;
    set_transaction_identity(&mut tx, user_id).await.map_err(|_| ApiError::Internal)?;

    let scores = matching_repo::list_user_matches(&mut tx, user_id, limit, offset).await?;
    tx.commit().await.map_err(|_| ApiError::Internal)?;

    Ok((StatusCode::OK, Json(scores)))
}

/// POST /api/v1/opportunities/:id_or_slug/strategy
///
/// Generates an evidence-grounded project strategy converting opportunity requirements
/// into actionable architecture, MVP scope, milestones, and risk registers.
pub async fn generate_opportunity_strategy(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Path(id_or_slug): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = auth_user.0.id;
    let admin_identity = AdminIdentity::from_authenticated_user(&auth_user.0);

    // 1. Resolve opportunity
    let opp = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &id_or_slug,
        Some(user_id),
        admin_identity.as_ref(),
    )
    .await?
    .ok_or_else(|| ApiError::NotFound("Opportunity not found or unavailable.".to_string()))?;

    // 2. Start transaction with user identity
    let mut tx = pool.begin().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to start strategy transaction");
        ApiError::Internal
    })?;

    set_transaction_identity(&mut tx, user_id).await.map_err(|e| {
        tracing::error!(error = %e, "Failed to set transaction identity for strategy");
        ApiError::Internal
    })?;

    // 3. Fetch optional user profile (empty profile uses default fallback)
    let profile = profile_repo::get_profile_by_user_id(&mut tx, user_id).await?;

    // 4. Fetch opportunity rules, sources, evidence, assessment, and match score
    let rules = eligibility_repo::get_rules_for_opportunity(&pool, opp.opportunity.id).await?;
    let sources = opportunity_repo::get_opportunity_sources(&pool, opp.opportunity.id).await?;
    let evidence = opportunity_repo::get_opportunity_evidence(&pool, opp.opportunity.id).await?;
    let assessment = eligibility_repo::get_assessment(&mut tx, user_id, opp.opportunity.id).await?;
    let match_score = matching_repo::get_match_score(&mut tx, user_id, opp.opportunity.id).await?;

    // 5. Check AI enrichment client
    let mut mode = GenerationMode::Deterministic;
    let mut enriched_concepts = None;

    if let Some(ai_client) = GeminiStrategyClient::from_env() {
        let user_tech = profile.as_ref().map(|p| p.primary_technologies.join(", "));
        match ai_client.enrich_concepts(&opp.opportunity, user_tech.as_deref()).await {
            Ok(Some((c, d))) => {
                mode = GenerationMode::AiAssisted;
                enriched_concepts = Some((c, d));
            }
            Ok(None) | Err(_) => {
                mode = GenerationMode::AiFallback;
            }
        }
    }

    // 6. Synthesize strategy in domain engine
    let strategy_id = Uuid::new_v4();
    let now = Utc::now();
    let mut strategy = generate_deterministic_strategy(
        strategy_id,
        user_id,
        &opp.opportunity,
        &rules,
        &sources,
        &evidence,
        profile.as_ref(),
        assessment.map(|a| a.status),
        match_score.as_ref(),
        mode,
        now,
    );

    // If AI enrichment succeeded, integrate concepts and differentiation while preserving strict traceability
    if let Some((concepts, diff)) = enriched_concepts {
        strategy.concepts = concepts;
        strategy.differentiation = diff;
        strategy.generation_mode = GenerationMode::AiAssisted;
    }

    // 7. Persist strategy run
    strategy_repo::save_strategy_run(&mut tx, &strategy).await?;

    tx.commit().await.map_err(|e| {
        tracing::error!(error = %e, "Failed to commit strategy transaction");
        ApiError::Internal
    })?;

    Ok((StatusCode::OK, Json(strategy)))
}

/// GET /api/v1/opportunities/:id_or_slug/strategy
///
/// Fetches the latest stored strategy run for the authenticated user on this opportunity.
pub async fn get_opportunity_strategy(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Path(id_or_slug): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = auth_user.0.id;
    let admin_identity = AdminIdentity::from_authenticated_user(&auth_user.0);

    let opp = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &id_or_slug,
        Some(user_id),
        admin_identity.as_ref(),
    )
    .await?
    .ok_or_else(|| ApiError::NotFound("Opportunity not found or unavailable.".to_string()))?;

    let mut tx = pool.begin().await.map_err(|_| ApiError::Internal)?;
    set_transaction_identity(&mut tx, user_id).await.map_err(|_| ApiError::Internal)?;

    let strategy = strategy_repo::get_strategy_run(&mut tx, user_id, opp.opportunity.id).await?;
    tx.commit().await.map_err(|_| ApiError::Internal)?;

    match strategy {
        Some(s) => Ok((StatusCode::OK, Json(s))),
        None => Err(ApiError::NotFound(
            "No project strategy found for this opportunity. Run strategy generation first.".to_string(),
        )),
    }
}

/// GET /api/v1/strategies/:id
///
/// Retrieves a specific strategy run by its UUID for the authenticated user.
pub async fn get_strategy_by_id(
    State(pool): State<PgPool>,
    auth_user: AuthUser,
    Path(strategy_id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    let user_id = auth_user.0.id;

    let mut tx = pool.begin().await.map_err(|_| ApiError::Internal)?;
    set_transaction_identity(&mut tx, user_id).await.map_err(|_| ApiError::Internal)?;

    let strategy = strategy_repo::get_strategy_by_id(&mut tx, user_id, strategy_id).await?;
    tx.commit().await.map_err(|_| ApiError::Internal)?;

    match strategy {
        Some(s) => Ok((StatusCode::OK, Json(s))),
        None => Err(ApiError::NotFound(
            "Strategy run not found or access denied.".to_string(),
        )),
    }
}
