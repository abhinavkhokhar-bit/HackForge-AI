//! Database repository for storing and querying explainable opportunity match scores.

use crate::db::DbError;
use domain::matching::{
    FactorScoreBreakdown, MatchConfidence, MatchEligibilityContext, OpportunityMatchScore,
};
use sqlx::{Postgres, Row, Transaction};
use std::str::FromStr;
use uuid::Uuid;

/// Contributing factors payload structure serialized into JSONB in `match_scores.contributing_factors`.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct ContributingFactorsJson {
    factor_breakdowns: Vec<FactorScoreBreakdown>,
    strongest_factors: Vec<String>,
    weakest_factors: Vec<String>,
    missing_skills: Vec<String>,
    missing_technologies: Vec<String>,
    improvement_recommendations: Vec<String>,
}

/// Persists or updates an opportunity match score within an authenticated transaction.
/// Upserts on `(user_id, opportunity_id)`.
pub async fn save_match_score(
    tx: &mut Transaction<'_, Postgres>,
    score: &OpportunityMatchScore,
) -> Result<(), DbError> {
    let factors_payload = ContributingFactorsJson {
        factor_breakdowns: score.factor_breakdowns.clone(),
        strongest_factors: score.strongest_factors.clone(),
        weakest_factors: score.weakest_factors.clone(),
        missing_skills: score.missing_skills.clone(),
        missing_technologies: score.missing_technologies.clone(),
        improvement_recommendations: score.improvement_recommendations.clone(),
    };

    let factors_json =
        serde_json::to_value(&factors_payload).map_err(|_| DbError::QueryError)?;

    // Map sub-scores for legacy / indexed numeric columns:
    let skills_score = score
        .factor_breakdowns
        .iter()
        .find(|f| f.factor_id == "skills_overlap")
        .map(|f| (f.earned_points as f64 / f.max_points.max(1) as f64) * 100.0)
        .unwrap_or(0.0);

    let eligibility_score = match score.eligibility_status {
        MatchEligibilityContext::Eligible => 100.0,
        MatchEligibilityContext::NeedsVerification => 50.0,
        MatchEligibilityContext::Ineligible => 0.0,
        MatchEligibilityContext::NotAssessed => 0.0,
    };

    let time_commitment_score = score
        .factor_breakdowns
        .iter()
        .find(|f| f.factor_id == "available_time_fit")
        .map(|f| (f.earned_points as f64 / f.max_points.max(1) as f64) * 100.0)
        .unwrap_or(0.0);

    let portfolio_score = score
        .factor_breakdowns
        .iter()
        .find(|f| f.factor_id == "context_fit")
        .map(|f| (f.earned_points as f64 / f.max_points.max(1) as f64) * 100.0)
        .unwrap_or(0.0);

    sqlx::query(
        r#"
        INSERT INTO public.match_scores (
            id, user_id, opportunity_id, overall_score, skills_score,
            eligibility_score, time_commitment_score, portfolio_score,
            contributing_factors, calculated_at, coverage_percentage,
            confidence_level, algorithm_version, eligibility_status,
            is_actionable, action_recommendation
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16
        )
        ON CONFLICT (user_id, opportunity_id) DO UPDATE SET
            overall_score = EXCLUDED.overall_score,
            skills_score = EXCLUDED.skills_score,
            eligibility_score = EXCLUDED.eligibility_score,
            time_commitment_score = EXCLUDED.time_commitment_score,
            portfolio_score = EXCLUDED.portfolio_score,
            contributing_factors = EXCLUDED.contributing_factors,
            calculated_at = EXCLUDED.calculated_at,
            coverage_percentage = EXCLUDED.coverage_percentage,
            confidence_level = EXCLUDED.confidence_level,
            algorithm_version = EXCLUDED.algorithm_version,
            eligibility_status = EXCLUDED.eligibility_status,
            is_actionable = EXCLUDED.is_actionable,
            action_recommendation = EXCLUDED.action_recommendation
        "#,
    )
    .bind(score.id)
    .bind(score.user_id)
    .bind(score.opportunity_id)
    .bind(score.overall_score as f64)
    .bind(skills_score)
    .bind(eligibility_score)
    .bind(time_commitment_score)
    .bind(portfolio_score)
    .bind(factors_json)
    .bind(score.calculated_at)
    .bind(score.coverage_percentage as f64)
    .bind(score.confidence.as_str())
    .bind(&score.algorithm_version)
    .bind(score.eligibility_status.as_str())
    .bind(score.is_actionable)
    .bind(&score.action_recommendation)
    .execute(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(
            error = %e,
            user_id = %score.user_id,
            opportunity_id = %score.opportunity_id,
            "Failed to persist match score"
        );
        DbError::QueryError
    })?;

    Ok(())
}

/// Retrieves the latest stored match score for a given user and opportunity.
pub async fn get_match_score(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    opportunity_id: Uuid,
) -> Result<Option<OpportunityMatchScore>, DbError> {
    let row_opt = sqlx::query(
        r#"
        SELECT 
            id, user_id, opportunity_id,
            overall_score::DOUBLE PRECISION AS overall_score,
            contributing_factors,
            calculated_at,
            coverage_percentage::DOUBLE PRECISION AS coverage_percentage,
            confidence_level,
            algorithm_version, eligibility_status, is_actionable,
            action_recommendation
        FROM public.match_scores
        WHERE user_id = $1 AND opportunity_id = $2
        "#,
    )
    .bind(user_id)
    .bind(opportunity_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(
            error = %e,
            user_id = %user_id,
            opportunity_id = %opportunity_id,
            "Failed to fetch match score"
        );
        DbError::QueryError
    })?;

    match row_opt {
        Some(row) => {
            let overall_f: f64 = row.try_get("overall_score").map_err(|_| DbError::QueryError)?;
            let coverage_f: f64 = row
                .try_get("coverage_percentage")
                .map_err(|_| DbError::QueryError)?;
            let conf_str: String = row
                .try_get("confidence_level")
                .map_err(|_| DbError::QueryError)?;
            let confidence = match conf_str.to_uppercase().as_str() {
                "HIGH" => MatchConfidence::High,
                "MEDIUM" => MatchConfidence::Medium,
                _ => MatchConfidence::Low,
            };

            let elig_str: String = row
                .try_get("eligibility_status")
                .map_err(|_| DbError::QueryError)?;
            let eligibility_status = match elig_str.to_uppercase().as_str() {
                "ELIGIBLE" => MatchEligibilityContext::Eligible,
                "NEEDS_VERIFICATION" => MatchEligibilityContext::NeedsVerification,
                "INELIGIBLE" => MatchEligibilityContext::Ineligible,
                _ => MatchEligibilityContext::NotAssessed,
            };

            let factors_json: serde_json::Value = row
                .try_get("contributing_factors")
                .map_err(|_| DbError::QueryError)?;
            let factors_payload: ContributingFactorsJson =
                serde_json::from_value(factors_json).map_err(|_| DbError::QueryError)?;

            Ok(Some(OpportunityMatchScore {
                id: row.try_get("id").map_err(|_| DbError::QueryError)?,
                user_id: row.try_get("user_id").map_err(|_| DbError::QueryError)?,
                opportunity_id: row.try_get("opportunity_id").map_err(|_| DbError::QueryError)?,
                overall_score: overall_f.round() as u32,
                coverage_percentage: coverage_f.round() as u32,
                confidence,
                eligibility_status,
                is_actionable: row.try_get("is_actionable").map_err(|_| DbError::QueryError)?,
                action_recommendation: row
                    .try_get("action_recommendation")
                    .map_err(|_| DbError::QueryError)?,
                factor_breakdowns: factors_payload.factor_breakdowns,
                strongest_factors: factors_payload.strongest_factors,
                weakest_factors: factors_payload.weakest_factors,
                missing_skills: factors_payload.missing_skills,
                missing_technologies: factors_payload.missing_technologies,
                improvement_recommendations: factors_payload.improvement_recommendations,
                calculated_at: row.try_get("calculated_at").map_err(|_| DbError::QueryError)?,
                algorithm_version: row
                    .try_get("algorithm_version")
                    .map_err(|_| DbError::QueryError)?,
            }))
        }
        None => Ok(None),
    }
}

/// Lists all persisted match scores for the authenticated user, ordered by overall score DESC.
pub async fn list_user_matches(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<OpportunityMatchScore>, DbError> {
    let rows = sqlx::query(
        r#"
        SELECT 
            id, user_id, opportunity_id,
            overall_score::DOUBLE PRECISION AS overall_score,
            contributing_factors,
            calculated_at,
            coverage_percentage::DOUBLE PRECISION AS coverage_percentage,
            confidence_level,
            algorithm_version, eligibility_status, is_actionable,
            action_recommendation
        FROM public.match_scores
        WHERE user_id = $1
        ORDER BY overall_score DESC, calculated_at DESC
        LIMIT $2 OFFSET $3
        "#,
    )
    .bind(user_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, user_id = %user_id, "Failed to list user match scores");
        DbError::QueryError
    })?;

    let mut scores = Vec::with_capacity(rows.len());
    for row in rows {
        let overall_f: f64 = row.try_get("overall_score").map_err(|_| DbError::QueryError)?;
        let coverage_f: f64 = row
            .try_get("coverage_percentage")
            .map_err(|_| DbError::QueryError)?;
        let conf_str: String = row
            .try_get("confidence_level")
            .map_err(|_| DbError::QueryError)?;
        let confidence = match conf_str.to_uppercase().as_str() {
            "HIGH" => MatchConfidence::High,
            "MEDIUM" => MatchConfidence::Medium,
            _ => MatchConfidence::Low,
        };

        let elig_str: String = row
            .try_get("eligibility_status")
            .map_err(|_| DbError::QueryError)?;
        let eligibility_status = match elig_str.to_uppercase().as_str() {
            "ELIGIBLE" => MatchEligibilityContext::Eligible,
            "NEEDS_VERIFICATION" => MatchEligibilityContext::NeedsVerification,
            "INELIGIBLE" => MatchEligibilityContext::Ineligible,
            _ => MatchEligibilityContext::NotAssessed,
        };

        let factors_json: serde_json::Value = row
            .try_get("contributing_factors")
            .map_err(|_| DbError::QueryError)?;
        let factors_payload: ContributingFactorsJson =
            serde_json::from_value(factors_json).map_err(|_| DbError::QueryError)?;

        scores.push(OpportunityMatchScore {
            id: row.try_get("id").map_err(|_| DbError::QueryError)?,
            user_id: row.try_get("user_id").map_err(|_| DbError::QueryError)?,
            opportunity_id: row.try_get("opportunity_id").map_err(|_| DbError::QueryError)?,
            overall_score: overall_f.round() as u32,
            coverage_percentage: coverage_f.round() as u32,
            confidence,
            eligibility_status,
            is_actionable: row.try_get("is_actionable").map_err(|_| DbError::QueryError)?,
            action_recommendation: row
                .try_get("action_recommendation")
                .map_err(|_| DbError::QueryError)?,
            factor_breakdowns: factors_payload.factor_breakdowns,
            strongest_factors: factors_payload.strongest_factors,
            weakest_factors: factors_payload.weakest_factors,
            missing_skills: factors_payload.missing_skills,
            missing_technologies: factors_payload.missing_technologies,
            improvement_recommendations: factors_payload.improvement_recommendations,
            calculated_at: row.try_get("calculated_at").map_err(|_| DbError::QueryError)?,
            algorithm_version: row
                .try_get("algorithm_version")
                .map_err(|_| DbError::QueryError)?,
        });
    }

    Ok(scores)
}
