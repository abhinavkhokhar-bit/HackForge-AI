//! # Execution Workspace API Endpoints
//!
//! Exposes RESTful routes for execution plans, milestones, tasks, and deterministic progress.

use crate::auth::AuthUser;
use crate::db::{
    execution_repo, opportunity_repo, set_transaction_identity, strategy_repo, DbError,
};
use crate::error::ApiError;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use chrono::Utc;
use domain::execution::{
    calculate_execution_progress, seed_milestones_and_tasks_from_strategy,
    CreateExecutionPlanRequest, CreateMilestoneRequest, CreateTaskRequest, ExecutionMilestone,
    ExecutionPlan, ExecutionPlanDetail, ExecutionProgress, ExecutionTask, MilestoneStatus,
    PlanStatus, TaskPriority, TaskStatus, UpdateExecutionPlanRequest, UpdateMilestoneRequest,
    UpdateTaskRequest,
};
use sqlx::PgPool;
use uuid::Uuid;

/// `POST /api/v1/opportunities/:id/execution-plans`
///
/// Creates or initializes an execution plan for the given opportunity, optionally
/// seeding milestones and tasks from an existing evidence-grounded strategy run.
pub async fn create_or_initialize_plan(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(id_or_slug): Path<String>,
    Json(payload): Json<CreateExecutionPlanRequest>,
) -> Result<impl IntoResponse, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    // Resolve opportunity by ID or slug
    let opp_detail = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &id_or_slug,
        Some(user.id),
        None,
    )
    .await
    .map_err(ApiError::Database)?
    .ok_or_else(|| ApiError::NotFound("Opportunity not found".to_string()))?;
    let opportunity = opp_detail.opportunity;

    // Check if an existing strategy run exists to link and optionally seed from
    let existing_strategy = strategy_repo::get_strategy_run(&mut tx, user.id, opportunity.id)
        .await
        .map_err(ApiError::Database)?;

    // Validate selected concept belongs to the existing strategy run if specified.
    // Executed before idempotent return so invalid requests are never masked by an existing plan.
    validate_selected_concept_id(
        payload.selected_concept_id.as_deref(),
        existing_strategy.as_ref(),
    )?;

    // Check if an existing plan already exists for this (user, opportunity).
    // If so, return it idempotently without resetting progress or overwriting user changes.
    if let Some(existing_plan) = execution_repo::get_plan_by_opportunity_id(&mut tx, user.id, opportunity.id)
        .await
        .map_err(ApiError::Database)?
    {
        let detail = execution_repo::get_plan_detail(&mut tx, user.id, existing_plan.id)
            .await
            .map_err(ApiError::Database)?
            .ok_or(ApiError::Internal)?;
        tx.commit().await.map_err(|_| DbError::TransactionError)?;
        return Ok((StatusCode::OK, Json(detail)).into_response());
    }

    let now = Utc::now();
    let plan_id = Uuid::new_v4();

    let strategy_run_id = existing_strategy.as_ref().map(|s| s.id);
    let selected_concept = payload
        .selected_concept_id
        .or_else(|| existing_strategy.as_ref().map(|s| s.recommended_concept_id.clone()));

    let default_title = format!("{} Execution Plan", opportunity.title);
    let plan_title = payload.title.unwrap_or(default_title);

    let plan = ExecutionPlan {
        id: plan_id,
        user_id: user.id,
        opportunity_id: opportunity.id,
        strategy_run_id,
        selected_concept_id: selected_concept,
        title: plan_title,
        description: payload.description,
        status: PlanStatus::NotStarted,
        start_date: payload.start_date,
        target_completion_date: payload.target_completion_date,
        created_at: now,
        updated_at: now,
    };

    let saved_plan = execution_repo::upsert_plan(&mut tx, &plan)
        .await
        .map_err(ApiError::Database)?;

    // If strategy seeding was requested and a strategy exists, seed milestones & tasks
    if payload.initialize_from_strategy {
        if let Some(ref strat) = existing_strategy {
            // Only seed if no milestones exist yet for this plan
            let existing_ms = execution_repo::get_milestones_by_plan(&mut tx, saved_plan.id)
                .await
                .map_err(ApiError::Database)?;

            if existing_ms.is_empty() {
                let (milestones, tasks) =
                    seed_milestones_and_tasks_from_strategy(saved_plan.id, strat);
                execution_repo::create_milestones_batch(&mut tx, &milestones)
                    .await
                    .map_err(ApiError::Database)?;
                execution_repo::create_tasks_batch(&mut tx, &tasks)
                    .await
                    .map_err(ApiError::Database)?;
            }
        }
    }

    // Assemble and return the detailed plan
    let detail = execution_repo::get_plan_detail(&mut tx, user.id, saved_plan.id)
        .await
        .map_err(ApiError::Database)?
        .ok_or(ApiError::Internal)?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok((StatusCode::CREATED, Json(detail)).into_response())
}

/// `GET /api/v1/opportunities/:id/execution-plan`
///
/// Retrieves the existing execution plan for a specific opportunity if one exists.
pub async fn get_opportunity_plan(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(id_or_slug): Path<String>,
) -> Result<Json<ExecutionPlanDetail>, ApiError> {
    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let opp_detail = opportunity_repo::get_opportunity_by_id_or_slug(
        &pool,
        &id_or_slug,
        Some(user.id),
        None,
    )
    .await
    .map_err(ApiError::Database)?
    .ok_or_else(|| ApiError::NotFound("Opportunity not found".to_string()))?;
    let opportunity = opp_detail.opportunity;

    let plan_opt = execution_repo::get_plan_by_opportunity_id(&mut tx, user.id, opportunity.id)
        .await
        .map_err(ApiError::Database)?;

    let plan = match plan_opt {
        Some(p) => p,
        None => {
            return Err(ApiError::NotFound(
                "No execution plan has been initialized for this opportunity.".into(),
            ))
        }
    };

    let detail = execution_repo::get_plan_detail(&mut tx, user.id, plan.id)
        .await
        .map_err(ApiError::Database)?
        .ok_or_else(|| ApiError::NotFound("Plan detail not found".into()))?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok(Json(detail))
}

/// `GET /api/v1/me/execution-plans`
///
/// Lists all execution plans belonging to the authenticated user.
pub async fn list_user_plans(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
) -> Result<Json<Vec<ExecutionPlan>>, ApiError> {
    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let plans = execution_repo::list_user_plans(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok(Json(plans))
}

/// `GET /api/v1/execution-plans/:id`
///
/// Retrieves the complete execution plan detail by plan UUID.
pub async fn get_plan_by_id(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(plan_id): Path<Uuid>,
) -> Result<Json<ExecutionPlanDetail>, ApiError> {
    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let detail = execution_repo::get_plan_detail(&mut tx, user.id, plan_id)
        .await
        .map_err(ApiError::Database)?
        .ok_or_else(|| ApiError::NotFound("Execution plan not found".to_string()))?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok(Json(detail))
}

/// `PATCH /api/v1/execution-plans/:id`
///
/// Partially updates execution plan properties.
pub async fn update_plan(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(plan_id): Path<Uuid>,
    Json(payload): Json<UpdateExecutionPlanRequest>,
) -> Result<Json<ExecutionPlan>, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let updated = execution_repo::update_plan_partial(&mut tx, user.id, plan_id, &payload)
        .await
        .map_err(ApiError::Database)?
        .ok_or_else(|| ApiError::NotFound("Execution plan not found".to_string()))?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok(Json(updated))
}

/// `DELETE /api/v1/execution-plans/:id`
///
/// Deletes an execution plan and cascades to its milestones and tasks.
pub async fn delete_plan(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(plan_id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let deleted = execution_repo::delete_plan(&mut tx, user.id, plan_id)
        .await
        .map_err(ApiError::Database)?;

    if !deleted {
        return Err(ApiError::NotFound("Execution plan not found".to_string()));
    }

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/v1/execution-plans/:id/milestones`
///
/// Creates a new milestone within the specified execution plan.
pub async fn create_milestone(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(plan_id): Path<Uuid>,
    Json(payload): Json<CreateMilestoneRequest>,
) -> Result<impl IntoResponse, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    // Verify parent plan ownership
    let _ = execution_repo::get_plan_by_id(&mut tx, user.id, plan_id)
        .await
        .map_err(ApiError::Database)?
        .ok_or_else(|| ApiError::NotFound("Parent execution plan not found".to_string()))?;

    let now = Utc::now();
    let milestone = ExecutionMilestone {
        id: Uuid::new_v4(),
        execution_plan_id: plan_id,
        title: payload.title.trim().to_string(),
        description: payload.description,
        sequence_order: payload.sequence_order.unwrap_or(1),
        status: MilestoneStatus::NotStarted,
        target_date: payload.target_date,
        completed_at: None,
        created_at: now,
        updated_at: now,
    };

    let created = execution_repo::create_milestone(&mut tx, &milestone)
        .await
        .map_err(ApiError::Database)?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok((StatusCode::CREATED, Json(created)))
}

/// `PATCH /api/v1/execution-milestones/:id`
///
/// Partially updates an execution milestone.
pub async fn update_milestone(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(milestone_id): Path<Uuid>,
    Json(payload): Json<UpdateMilestoneRequest>,
) -> Result<Json<ExecutionMilestone>, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let updated = execution_repo::update_milestone(&mut tx, milestone_id, &payload)
        .await
        .map_err(ApiError::Database)?
        .ok_or_else(|| ApiError::NotFound("Execution milestone not found".to_string()))?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok(Json(updated))
}

/// `DELETE /api/v1/execution-milestones/:id`
///
/// Deletes an execution milestone.
pub async fn delete_milestone(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(milestone_id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let deleted = execution_repo::delete_milestone(&mut tx, milestone_id)
        .await
        .map_err(ApiError::Database)?;

    if !deleted {
        return Err(ApiError::NotFound("Execution milestone not found".to_string()));
    }

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/v1/execution-plans/:id/tasks`
///
/// Creates a new task within the specified execution plan.
pub async fn create_task(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(plan_id): Path<Uuid>,
    Json(payload): Json<CreateTaskRequest>,
) -> Result<impl IntoResponse, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    // Verify parent plan ownership
    let _ = execution_repo::get_plan_by_id(&mut tx, user.id, plan_id)
        .await
        .map_err(ApiError::Database)?
        .ok_or_else(|| ApiError::NotFound("Parent execution plan not found".to_string()))?;

    let now = Utc::now();
    let task = ExecutionTask {
        id: Uuid::new_v4(),
        execution_plan_id: plan_id,
        milestone_id: payload.milestone_id,
        title: payload.title.trim().to_string(),
        description: payload.description,
        sequence_order: payload.sequence_order.unwrap_or(1),
        status: TaskStatus::Todo,
        priority: payload.priority.unwrap_or(TaskPriority::Medium),
        target_date: payload.target_date,
        notes: payload.notes,
        reference_url: payload.reference_url,
        completed_at: None,
        created_at: now,
        updated_at: now,
    };

    let created = execution_repo::create_task(&mut tx, &task)
        .await
        .map_err(ApiError::Database)?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok((StatusCode::CREATED, Json(created)))
}

/// `PATCH /api/v1/execution-tasks/:id`
///
/// Partially updates an execution task.
pub async fn update_task(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(task_id): Path<Uuid>,
    Json(payload): Json<UpdateTaskRequest>,
) -> Result<Json<ExecutionTask>, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let updated = execution_repo::update_task(&mut tx, task_id, &payload)
        .await
        .map_err(ApiError::Database)?
        .ok_or_else(|| ApiError::NotFound("Execution task not found".to_string()))?;

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok(Json(updated))
}

/// `DELETE /api/v1/execution-tasks/:id`
///
/// Deletes an execution task.
pub async fn delete_task(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(task_id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let deleted = execution_repo::delete_task(&mut tx, task_id)
        .await
        .map_err(ApiError::Database)?;

    if !deleted {
        return Err(ApiError::NotFound("Execution task not found".to_string()));
    }

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/execution-plans/:id/progress`
///
/// Computes and returns deterministic progress metrics for the execution plan.
pub async fn get_plan_progress(
    State(pool): State<PgPool>,
    AuthUser(user): AuthUser,
    Path(plan_id): Path<Uuid>,
) -> Result<Json<ExecutionProgress>, ApiError> {
    let mut tx = pool.begin().await.map_err(|_| DbError::TransactionError)?;
    set_transaction_identity(&mut tx, user.id)
        .await
        .map_err(ApiError::Database)?;

    let _ = execution_repo::get_plan_by_id(&mut tx, user.id, plan_id)
        .await
        .map_err(ApiError::Database)?
        .ok_or_else(|| ApiError::NotFound("Execution plan not found".to_string()))?;

    let milestones = execution_repo::get_milestones_by_plan(&mut tx, plan_id)
        .await
        .map_err(ApiError::Database)?;
    let tasks = execution_repo::get_tasks_by_plan(&mut tx, plan_id)
        .await
        .map_err(ApiError::Database)?;

    let progress = calculate_execution_progress(plan_id, &milestones, &tasks);

    tx.commit().await.map_err(|_| DbError::TransactionError)?;

    Ok(Json(progress))
}

/// Validates that a caller-supplied `selected_concept_id` belongs to the
/// existing `OpportunityStrategy` for the target `(user, opportunity)`.
///
/// - `None` is always permitted (falls back to `recommended_concept_id` if a strategy exists,
///   or `None` for a standalone manual plan).
/// - `Some(id)` requires `existing_strategy` to be `Some` and contain a concept with `c.id == id`.
pub(crate) fn validate_selected_concept_id(
    selected_concept_id: Option<&str>,
    existing_strategy: Option<&domain::strategy::OpportunityStrategy>,
) -> Result<(), ApiError> {
    let Some(concept_id) = selected_concept_id else {
        return Ok(());
    };

    match existing_strategy {
        Some(strat) => {
            if strat.concepts.iter().any(|c| c.id == concept_id) {
                Ok(())
            } else {
                Err(ApiError::Validation(format!(
                    "Selected concept ID '{concept_id}' does not exist in the strategy run for this opportunity."
                )))
            }
        }
        None => Err(ApiError::Validation(
            "Cannot specify selected_concept_id without an existing strategy run for this opportunity."
                .to_string(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::validate_selected_concept_id;
    use chrono::Utc;
    use domain::matching::MatchEligibilityContext;
    use domain::strategy::{
        DemoSubmissionStrategy, GenerationMode, MvpDefinition, OpportunityStrategy,
        OpportunityUnderstanding, ProjectConcept, TechnicalArchitecture,
    };
    use uuid::Uuid;

    fn make_strategy(concept_ids: &[&str]) -> OpportunityStrategy {
        let concepts = concept_ids
            .iter()
            .map(|id| ProjectConcept {
                id: (*id).to_string(),
                name: format!("Concept {id}"),
                pitch: "Pitch".to_string(),
                problem_statement: "Problem".to_string(),
                target_user: "Developer".to_string(),
                proposed_solution: "Solution".to_string(),
                core_workflow: vec![],
                fit_rationale: "Fit".to_string(),
                differentiator: "Diff".to_string(),
                technical_challenge: "Challenge".to_string(),
                feasibility_assessment: "Feasible".to_string(),
                addressed_requirements: vec![],
                validation_assumptions: vec![],
            })
            .collect();

        OpportunityStrategy {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            generation_mode: GenerationMode::Deterministic,
            algorithm_version: "1.0.0".to_string(),
            is_actionable: true,
            eligibility_context: MatchEligibilityContext::Eligible,
            matching_score: Some(80),
            matching_confidence: None,
            advisory_warnings: vec![],
            opportunity_understanding: OpportunityUnderstanding {
                title: "Opp".to_string(),
                category: "hackathon".to_string(),
                organizer: "Org".to_string(),
                core_challenge: "Core".to_string(),
                deliverables: vec![],
                explicit_technologies: vec![],
                eligibility_constraints: vec![],
                submission_requirements: vec![],
                judging_criteria: vec![],
                deadlines: vec![],
                extracted_requirements: vec![],
            },
            concepts,
            recommended_concept_id: concept_ids.first().copied().unwrap_or_default().to_string(),
            differentiation: vec![],
            technical_architecture: TechnicalArchitecture {
                recommended_concept_id: concept_ids.first().copied().unwrap_or_default().to_string(),
                frontend: "Next.js".to_string(),
                backend: "Rust Axum".to_string(),
                database: "PostgreSQL 16".to_string(),
                ai_model: None,
                external_integrations: vec![],
                data_flow: vec![],
                modules: vec![],
                security_considerations: vec![],
                deployment_considerations: vec![],
            },
            mvp_definition: MvpDefinition {
                core_journey: "Journey".to_string(),
                must_build: vec![],
                should_build: vec![],
                could_build: vec![],
                explicitly_deferred: vec![],
                must_work_live: vec![],
                acceptable_mocks: vec![],
                unacceptable_mocks: vec![],
            },
            implementation_roadmap: vec![],
            risk_register: vec![],
            demo_and_submission: DemoSubmissionStrategy {
                demo_narrative: "Demo".to_string(),
                key_journey: "Journey".to_string(),
                must_work_live: vec![],
                sample_data_features: vec![],
                evidence_to_collect: vec![],
                required_artifacts: vec![],
                submission_checklist: vec![],
            },
            traceability_matrix: vec![],
            generation_notes: String::new(),
            calculated_at: Utc::now(),
        }
    }

    #[test]
    fn accepts_valid_concept_in_strategy_run() {
        let strat = make_strategy(&["concept-1", "concept-2"]);
        assert!(validate_selected_concept_id(Some("concept-2"), Some(&strat)).is_ok());
    }

    #[test]
    fn rejects_unknown_or_cross_opportunity_concept() {
        let strat = make_strategy(&["concept-1", "concept-2"]);
        let err = validate_selected_concept_id(Some("concept-from-other-opp"), Some(&strat))
            .expect_err("unknown concept must be rejected");
        assert!(err.to_string().contains("does not exist"));
    }

    #[test]
    fn rejects_selected_concept_without_strategy_run() {
        let err = validate_selected_concept_id(Some("concept-1"), None)
            .expect_err("selected concept without strategy run must be rejected");
        assert!(err.to_string().contains("without an existing strategy run"));
    }

    #[test]
    fn accepts_none_selected_concept_with_or_without_strategy() {
        let strat = make_strategy(&["concept-1"]);
        assert!(validate_selected_concept_id(None, Some(&strat)).is_ok());
        assert!(validate_selected_concept_id(None, None).is_ok());
    }
}
