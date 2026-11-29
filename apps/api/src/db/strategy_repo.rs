//! Database repository for persisting and retrieving evidence-grounded strategy runs.

use crate::db::DbError;
use domain::strategy::OpportunityStrategy;
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;

/// Persists or updates an opportunity strategy run within an authenticated transaction.
/// Upserts on `(user_id, opportunity_id)`.
pub async fn save_strategy_run(
    tx: &mut Transaction<'_, Postgres>,
    strategy: &OpportunityStrategy,
) -> Result<(), DbError> {
    let payload_json = serde_json::to_value(strategy).map_err(|e| {
        tracing::error!(error = %e, "Failed to serialize strategy payload to JSON");
        DbError::QueryError
    })?;

    let concept_count = strategy.concepts.len().clamp(1, 3) as i32;

    sqlx::query(
        r#"
        INSERT INTO public.strategy_runs (
            id, user_id, opportunity_id, generation_mode, algorithm_version,
            selected_concept_id, concept_count, eligibility_context, is_actionable,
            payload, created_at, updated_at
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11
        )
        ON CONFLICT (user_id, opportunity_id) DO UPDATE SET
            generation_mode = EXCLUDED.generation_mode,
            algorithm_version = EXCLUDED.algorithm_version,
            selected_concept_id = EXCLUDED.selected_concept_id,
            concept_count = EXCLUDED.concept_count,
            eligibility_context = EXCLUDED.eligibility_context,
            is_actionable = EXCLUDED.is_actionable,
            payload = EXCLUDED.payload,
            updated_at = EXCLUDED.updated_at
        "#,
    )
    .bind(strategy.id)
    .bind(strategy.user_id)
    .bind(strategy.opportunity_id)
    .bind(strategy.generation_mode.as_str())
    .bind(&strategy.algorithm_version)
    .bind(Some(&strategy.recommended_concept_id))
    .bind(concept_count)
    .bind(strategy.eligibility_context.as_str())
    .bind(strategy.is_actionable)
    .bind(payload_json)
    .bind(strategy.calculated_at)
    .execute(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(
            error = %e,
            user_id = %strategy.user_id,
            opportunity_id = %strategy.opportunity_id,
            "Failed to persist strategy run"
        );
        DbError::QueryError
    })?;

    Ok(())
}

/// Retrieves the latest stored strategy run for a given user and opportunity.
pub async fn get_strategy_run(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    opportunity_id: Uuid,
) -> Result<Option<OpportunityStrategy>, DbError> {
    let row_opt = sqlx::query(
        r#"
        SELECT payload
        FROM public.strategy_runs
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
            "Failed to fetch strategy run"
        );
        DbError::QueryError
    })?;

    match row_opt {
        Some(row) => {
            let payload: serde_json::Value = row.try_get("payload").map_err(|_| DbError::QueryError)?;
            let strategy: OpportunityStrategy = serde_json::from_value(payload).map_err(|e| {
                tracing::error!(error = %e, "Failed to deserialize strategy payload from DB");
                DbError::QueryError
            })?;
            Ok(Some(strategy))
        }
        None => Ok(None),
    }
}

/// Retrieves a specific strategy run by its UUID for the authenticated user.
pub async fn get_strategy_by_id(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    strategy_id: Uuid,
) -> Result<Option<OpportunityStrategy>, DbError> {
    let row_opt = sqlx::query(
        r#"
        SELECT payload
        FROM public.strategy_runs
        WHERE id = $1 AND user_id = $2
        "#,
    )
    .bind(strategy_id)
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(
            error = %e,
            user_id = %user_id,
            strategy_id = %strategy_id,
            "Failed to fetch strategy run by ID"
        );
        DbError::QueryError
    })?;

    match row_opt {
        Some(row) => {
            let payload: serde_json::Value = row.try_get("payload").map_err(|_| DbError::QueryError)?;
            let strategy: OpportunityStrategy = serde_json::from_value(payload).map_err(|e| {
                tracing::error!(error = %e, "Failed to deserialize strategy payload by ID");
                DbError::QueryError
            })?;
            Ok(Some(strategy))
        }
        None => Ok(None),
    }
}
