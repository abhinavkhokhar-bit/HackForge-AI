//! Database repository for eligibility rules, requirement evidence, and persisted assessments.

use crate::db::DbError;
use domain::eligibility::{
    AssessmentStatus, EligibilityAssessment, EligibilityRule, RequirementFinding,
    RuleCategory, RuleEvidenceFinding, RuleOperator,
};
use sqlx::{PgPool, Postgres, Row, Transaction};
use std::collections::HashMap;
use std::str::FromStr;
use uuid::Uuid;

/// Fetches all active eligibility rules for a publicly accessible opportunity.
pub async fn get_rules_for_opportunity(
    pool: &PgPool,
    opportunity_id: Uuid,
) -> Result<Vec<EligibilityRule>, DbError> {
    let rows = sqlx::query(
        r#"
        SELECT 
            id, opportunity_id, rule_category, rule_operator, expected_value, 
            is_mandatory, description, created_at
        FROM public.eligibility_rules
        WHERE opportunity_id = $1
        ORDER BY created_at ASC
        "#,
    )
    .bind(opportunity_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, opportunity_id = %opportunity_id, "Failed to fetch eligibility rules");
        DbError::QueryError
    })?;

    let mut rules = Vec::with_capacity(rows.len());
    for row in rows {
        let cat_str: String = row.try_get("rule_category").map_err(|_| DbError::QueryError)?;
        let op_str: String = row.try_get("rule_operator").map_err(|_| DbError::QueryError)?;

        let rule_category = RuleCategory::from_str(&cat_str).map_err(|_| DbError::QueryError)?;
        let rule_operator = RuleOperator::from_str(&op_str).map_err(|_| DbError::QueryError)?;

        rules.push(EligibilityRule {
            id: row.try_get("id").map_err(|_| DbError::QueryError)?,
            opportunity_id: row.try_get("opportunity_id").map_err(|_| DbError::QueryError)?,
            rule_category,
            rule_operator,
            expected_value: row.try_get("expected_value").map_err(|_| DbError::QueryError)?,
            is_mandatory: row.try_get("is_mandatory").map_err(|_| DbError::QueryError)?,
            description: row.try_get("description").map_err(|_| DbError::QueryError)?,
            created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
        });
    }

    Ok(rules)
}

/// Fetches all requirement evidence excerpts and joins source metadata,
/// mapping them by rule UUID.
pub async fn get_evidence_for_opportunity_rules(
    pool: &PgPool,
    opportunity_id: Uuid,
) -> Result<HashMap<Uuid, Vec<RuleEvidenceFinding>>, DbError> {
    let rows = sqlx::query(
        r#"
        SELECT 
            e.id AS evidence_id,
            e.eligibility_rule_id,
            e.source_id,
            s.canonical_url AS source_url,
            s.source_title,
            s.verification_status AS source_verification_status,
            e.verbatim_text,
            e.section_reference,
            e.confidence_level,
            e.verified_at
        FROM public.requirement_evidence e
        JOIN public.opportunity_sources s ON s.id = e.source_id
        WHERE (e.opportunity_id = $1 OR e.eligibility_rule_id IN (
            SELECT r.id FROM public.eligibility_rules r WHERE r.opportunity_id = $1
        ))
        AND s.verification_status != 'rejected'
        ORDER BY e.created_at ASC
        "#,
    )
    .bind(opportunity_id)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, opportunity_id = %opportunity_id, "Failed to fetch requirement evidence for rules");
        DbError::QueryError
    })?;

    let mut map: HashMap<Uuid, Vec<RuleEvidenceFinding>> = HashMap::new();

    for row in rows {
        let rule_id: Option<Uuid> = row.try_get("eligibility_rule_id").map_err(|_| DbError::QueryError)?;
        if let Some(rid) = rule_id {
            let finding = RuleEvidenceFinding {
                evidence_id: row.try_get("evidence_id").map_err(|_| DbError::QueryError)?,
                source_id: row.try_get("source_id").map_err(|_| DbError::QueryError)?,
                source_url: row.try_get("source_url").ok(),
                source_title: row.try_get("source_title").ok(),
                source_verification_status: row.try_get("source_verification_status").ok(),
                verbatim_text: row.try_get("verbatim_text").map_err(|_| DbError::QueryError)?,
                section_reference: row.try_get("section_reference").ok(),
                confidence_level: row.try_get("confidence_level").map_err(|_| DbError::QueryError)?,
                verified_at: row.try_get("verified_at").map_err(|_| DbError::QueryError)?,
            };

            map.entry(rid).or_default().push(finding);
        }
    }

    Ok(map)
}

/// Persists an eligibility assessment under the caller's transaction-scoped identity.
/// Upserts on (user_id, opportunity_id) to reflect the latest profile evaluation.
pub async fn save_assessment(
    tx: &mut Transaction<'_, Postgres>,
    assessment: &EligibilityAssessment,
) -> Result<(), DbError> {
    let detailed_findings_json = serde_json::to_value(&assessment.detailed_findings)
        .map_err(|_| DbError::QueryError)?;

    sqlx::query(
        r#"
        INSERT INTO public.eligibility_assessments (
            id, user_id, opportunity_id, status, summary_reason, 
            detailed_findings, evaluated_at, profile_snapshot
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8
        )
        ON CONFLICT (user_id, opportunity_id) DO UPDATE SET
            status = EXCLUDED.status,
            summary_reason = EXCLUDED.summary_reason,
            detailed_findings = EXCLUDED.detailed_findings,
            evaluated_at = EXCLUDED.evaluated_at,
            profile_snapshot = EXCLUDED.profile_snapshot
        "#,
    )
    .bind(assessment.id)
    .bind(assessment.user_id)
    .bind(assessment.opportunity_id)
    .bind(assessment.status.as_str())
    .bind(&assessment.summary_reason)
    .bind(detailed_findings_json)
    .bind(assessment.evaluated_at)
    .bind(&assessment.profile_snapshot)
    .execute(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(
            error = %e, 
            user_id = %assessment.user_id, 
            opportunity_id = %assessment.opportunity_id, 
            "Failed to persist eligibility assessment"
        );
        DbError::QueryError
    })?;

    Ok(())
}

/// Retrieves an existing persisted eligibility assessment for the authenticated user.
pub async fn get_assessment(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    opportunity_id: Uuid,
) -> Result<Option<EligibilityAssessment>, DbError> {
    let row_opt = sqlx::query(
        r#"
        SELECT 
            id, user_id, opportunity_id, status, summary_reason, 
            detailed_findings, evaluated_at, profile_snapshot
        FROM public.eligibility_assessments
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
            "Failed to fetch eligibility assessment"
        );
        DbError::QueryError
    })?;

    match row_opt {
        Some(row) => {
            let status_str: String = row.try_get("status").map_err(|_| DbError::QueryError)?;
            let status = AssessmentStatus::from_str(&status_str).map_err(|_| DbError::QueryError)?;
            let findings_json: serde_json::Value =
                row.try_get("detailed_findings").map_err(|_| DbError::QueryError)?;
            let detailed_findings: Vec<RequirementFinding> =
                serde_json::from_value(findings_json).map_err(|_| DbError::QueryError)?;

            Ok(Some(EligibilityAssessment {
                id: row.try_get("id").map_err(|_| DbError::QueryError)?,
                user_id: row.try_get("user_id").map_err(|_| DbError::QueryError)?,
                opportunity_id: row.try_get("opportunity_id").map_err(|_| DbError::QueryError)?,
                status,
                summary_reason: row.try_get("summary_reason").map_err(|_| DbError::QueryError)?,
                detailed_findings,
                evaluated_at: row.try_get("evaluated_at").map_err(|_| DbError::QueryError)?,
                profile_snapshot: row.try_get("profile_snapshot").map_err(|_| DbError::QueryError)?,
            }))
        }
        None => Ok(None),
    }
}
