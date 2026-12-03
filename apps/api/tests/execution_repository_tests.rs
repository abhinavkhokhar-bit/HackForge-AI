//! PostgreSQL 16 integration tests for the Execution Workspace repository and HTTP routes.
//!
//! Covers:
//! A. Plan initialization, idempotency, concept validation, and cross-user isolation (HTTP + Repo)
//! B. Milestone & task CRUD, composite FK integrity, and deterministic progress calculations
//! C. Column-list `ON DELETE SET NULL` deletion semantics (milestone -> task, strategy_run -> plan)
//! D. Multi-tenant RLS isolation under `hackforge_backend`, anonymous restriction, and pool hygiene

mod common;

use api::auth::AuthService;
use api::config::AppConfig;
use api::db::{
    execution_repo, set_anonymous_transaction_identity, set_transaction_identity, strategy_repo,
};
use api::routes::create_router;
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use chrono::Utc;
use common::{create_test_opportunity, create_test_user};
use domain::execution::{
    calculate_execution_progress, ExecutionMilestone, ExecutionPlan, ExecutionPlanDetail,
    ExecutionProgress, ExecutionTask, MilestoneStatus, PlanStatus, TaskPriority, TaskStatus,
    UpdateExecutionPlanRequest, UpdateTaskRequest,
};
use domain::matching::MatchEligibilityContext;
use domain::strategy::{
    DemoSubmissionStrategy, GenerationMode, ImplementationMilestone, MvpDefinition,
    OpportunityStrategy, OpportunityUnderstanding, ProjectConcept, TechnicalArchitecture,
};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;

const TEST_JWT_SECRET: &str = "execution_test_jwt_secret_minimum_32_bytes_long!!";
const TEST_JWT_ISSUER: &str = "https://test.supabase.co/auth/v1";
const TEST_JWT_AUDIENCE: &str = "authenticated";

fn sign_test_jwt(user_id: Uuid) -> String {
    let now = Utc::now().timestamp();
    let claims = json!({
        "sub": user_id.to_string(),
        "iss": TEST_JWT_ISSUER,
        "aud": TEST_JWT_AUDIENCE,
        "exp": now + 3600,
        "nbf": now - 10,
        "email": format!("user_{}@hackforge.dev", user_id),
        "role": "authenticated"
    });
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(TEST_JWT_SECRET.as_bytes()),
    )
    .expect("Failed to sign test JWT")
}

fn make_test_strategy(user_id: Uuid, opportunity_id: Uuid, concept_ids: &[&str]) -> OpportunityStrategy {
    let concepts = concept_ids
        .iter()
        .map(|id| ProjectConcept {
            id: (*id).to_string(),
            name: format!("Concept {id}"),
            pitch: "Deterministic MVP pitch".to_string(),
            problem_statement: "Organizer problem statement".to_string(),
            target_user: "Developers".to_string(),
            proposed_solution: "Evidence-backed solution".to_string(),
            core_workflow: vec!["Step 1".to_string(), "Step 2".to_string()],
            fit_rationale: "Strong fit".to_string(),
            differentiator: "Proposed advantage".to_string(),
            technical_challenge: "Bounded scope".to_string(),
            feasibility_assessment: "High feasibility".to_string(),
            addressed_requirements: vec![],
            validation_assumptions: vec![],
        })
        .collect();

    OpportunityStrategy {
        id: Uuid::new_v4(),
        user_id,
        opportunity_id,
        generation_mode: GenerationMode::Deterministic,
        algorithm_version: "1.0.0".to_string(),
        is_actionable: true,
        eligibility_context: MatchEligibilityContext::Eligible,
        matching_score: Some(88),
        matching_confidence: None,
        advisory_warnings: vec![],
        opportunity_understanding: OpportunityUnderstanding {
            title: "Test Opportunity".to_string(),
            category: "hackathon".to_string(),
            organizer: "Test Org".to_string(),
            core_challenge: "Build a reliable tool".to_string(),
            deliverables: vec!["Git repo".to_string()],
            explicit_technologies: vec!["Rust".to_string()],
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
            frontend: "Next.js 15".to_string(),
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
            core_journey: "Core journey".to_string(),
            must_build: vec![],
            should_build: vec![],
            could_build: vec![],
            explicitly_deferred: vec![],
            must_work_live: vec![],
            acceptable_mocks: vec![],
            unacceptable_mocks: vec![],
        },
        implementation_roadmap: vec![ImplementationMilestone {
            id: "ms-1".to_string(),
            name: "Phase 1: Core Engine".to_string(),
            phase: "Foundation".to_string(),
            objective: "Build core engine".to_string(),
            tasks: vec!["Implement schema".to_string(), "Write tests".to_string()],
            dependencies: vec![],
            deliverables: vec!["Schema".to_string()],
            acceptance_criteria: vec!["Tests pass".to_string()],
            estimated_effort_range: "4-6 hours".to_string(),
            risks: vec![],
            verification_method: "Cargo test".to_string(),
        }],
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

async fn seed_strategy_for_user(
    pool: &PgPool,
    user_id: Uuid,
    opp_id: Uuid,
    concept_ids: &[&str],
) -> OpportunityStrategy {
    let strategy = make_test_strategy(user_id, opp_id, concept_ids);
    let mut tx = pool.begin().await.expect("begin tx");
    set_transaction_identity(&mut tx, user_id)
        .await
        .expect("set tx identity");
    strategy_repo::save_strategy_run(&mut tx, &strategy)
        .await
        .expect("save strategy run");
    tx.commit().await.expect("commit strategy run");
    strategy
}

// =============================================================================
// A. HTTP Route Tests: Plan Initialization, Idempotency, Concept Validation & Auth
// =============================================================================

#[sqlx::test(migrations = "./migrations")]
async fn test_http_plan_initialization_idempotency_and_concept_validation(pool: PgPool) {
    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    create_test_user(&pool, user_a).await;
    create_test_user(&pool, user_b).await;
    let opp_id = create_test_opportunity(&pool).await;
    let strategy_a = seed_strategy_for_user(&pool, user_a, opp_id, &["concept-1", "concept-2"]).await;

    let auth_service = Arc::new(AuthService::new_symmetric(
        TEST_JWT_SECRET,
        TEST_JWT_ISSUER,
        TEST_JWT_AUDIENCE,
    ));
    let app = create_router(&AppConfig::default(), Some(pool.clone()), auth_service);
    let token_a = sign_test_jwt(user_a);
    let token_b = sign_test_jwt(user_b);

    // 1. Unauthenticated request must return 401 Unauthorized
    let unauth_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/opportunities/{opp_id}/execution-plans"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({ "initialize_from_strategy": true }).to_string(),
        ))
        .unwrap();
    let unauth_res = app.clone().oneshot(unauth_req).await.unwrap();
    assert_eq!(unauth_res.status(), StatusCode::UNAUTHORIZED);

    // 2. Invalid concept selection must be rejected with 422 Unprocessable Entity
    let bad_concept_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/opportunities/{opp_id}/execution-plans"))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "selected_concept_id": "non-existent-concept",
                "initialize_from_strategy": true
            })
            .to_string(),
        ))
        .unwrap();
    let bad_concept_res = app.clone().oneshot(bad_concept_req).await.unwrap();
    assert_eq!(bad_concept_res.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 3. Valid concept selection initializes plan and seeds milestones/tasks (201 Created)
    let create_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/opportunities/{opp_id}/execution-plans"))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "selected_concept_id": "concept-2",
                "title": "Initial Sprint Plan",
                "initialize_from_strategy": true
            })
            .to_string(),
        ))
        .unwrap();
    let create_res = app.clone().oneshot(create_req).await.unwrap();
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let body_bytes = axum::body::to_bytes(create_res.into_body(), usize::MAX)
        .await
        .unwrap();
    let created_detail: ExecutionPlanDetail = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(created_detail.plan.user_id, user_a);
    assert_eq!(created_detail.plan.strategy_run_id, Some(strategy_a.id));
    assert_eq!(
        created_detail.plan.selected_concept_id.as_deref(),
        Some("concept-2")
    );
    assert!(!created_detail.milestones.is_empty());
    let first_task_id = created_detail.milestones[0].tasks[0].id;

    // 4. User A edits plan title/status and completes a task via HTTP
    let patch_plan_req = Request::builder()
        .method(Method::PATCH)
        .uri(format!("/api/v1/execution-plans/{}", created_detail.plan.id))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "User Edited Plan",
                "status": "IN_PROGRESS"
            })
            .to_string(),
        ))
        .unwrap();
    let patch_plan_res = app.clone().oneshot(patch_plan_req).await.unwrap();
    assert_eq!(patch_plan_res.status(), StatusCode::OK);

    let patch_task_req = Request::builder()
        .method(Method::PATCH)
        .uri(format!("/api/v1/execution-tasks/{first_task_id}"))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "status": "COMPLETED" }).to_string()))
        .unwrap();
    let patch_task_res = app.clone().oneshot(patch_task_req).await.unwrap();
    assert_eq!(patch_task_res.status(), StatusCode::OK);

    // Verify progress endpoint reflects the completed task
    let progress_req = Request::builder()
        .method(Method::GET)
        .uri(format!(
            "/api/v1/execution-plans/{}/progress",
            created_detail.plan.id
        ))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .body(Body::empty())
        .unwrap();
    let progress_res = app.clone().oneshot(progress_req).await.unwrap();
    assert_eq!(progress_res.status(), StatusCode::OK);
    let progress_bytes = axum::body::to_bytes(progress_res.into_body(), usize::MAX)
        .await
        .unwrap();
    let progress: ExecutionProgress = serde_json::from_slice(&progress_bytes).unwrap();
    assert_eq!(progress.completed_tasks, 1);

    // 5. Idempotency: repeated initialization returns 200 OK without resetting edits or progress
    let reinit_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/opportunities/{opp_id}/execution-plans"))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "title": "Should Not Overwrite",
                "initialize_from_strategy": true
            })
            .to_string(),
        ))
        .unwrap();
    let reinit_res = app.clone().oneshot(reinit_req).await.unwrap();
    assert_eq!(reinit_res.status(), StatusCode::OK);
    let reinit_bytes = axum::body::to_bytes(reinit_res.into_body(), usize::MAX)
        .await
        .unwrap();
    let reinit_detail: ExecutionPlanDetail = serde_json::from_slice(&reinit_bytes).unwrap();
    assert_eq!(reinit_detail.plan.id, created_detail.plan.id);
    assert_eq!(reinit_detail.plan.title, "User Edited Plan");
    assert_eq!(reinit_detail.plan.status, PlanStatus::InProgress);
    assert_eq!(
        reinit_detail.plan.selected_concept_id.as_deref(),
        Some("concept-2")
    );
    assert_eq!(reinit_detail.progress.completed_tasks, 1);

    // 6. Concept validation must NOT be bypassed merely because a plan already exists
    let reinit_bad_concept_req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/opportunities/{opp_id}/execution-plans"))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "selected_concept_id": "invalid-concept-on-reinit",
                "initialize_from_strategy": true
            })
            .to_string(),
        ))
        .unwrap();
    let reinit_bad_res = app.clone().oneshot(reinit_bad_concept_req).await.unwrap();
    assert_eq!(reinit_bad_res.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 7. User B cannot retrieve or modify User A's plan or task, and cannot use User A's strategy concept
    let b_get_opp_plan = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/opportunities/{opp_id}/execution-plan"))
        .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        app.clone().oneshot(b_get_opp_plan).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );

    let b_get_plan = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/execution-plans/{}", created_detail.plan.id))
        .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        app.clone().oneshot(b_get_plan).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );

    let b_patch_task = Request::builder()
        .method(Method::PATCH)
        .uri(format!("/api/v1/execution-tasks/{first_task_id}"))
        .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "status": "TODO" }).to_string()))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(b_patch_task).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );

    // User B has no strategy run -> supplying selected_concept_id must be rejected
    let b_concept_without_strat = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/opportunities/{opp_id}/execution-plans"))
        .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({
                "selected_concept_id": "concept-1",
                "initialize_from_strategy": false
            })
            .to_string(),
        ))
        .unwrap();
    assert_eq!(
        app.oneshot(b_concept_without_strat).await.unwrap().status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

// =============================================================================
// B. Milestone & Task Composite Integrity + Progress Calculation
// =============================================================================

#[sqlx::test(migrations = "./migrations")]
async fn test_milestone_task_integrity_and_progress_calculation(pool: PgPool) {
    let user_a = Uuid::new_v4();
    create_test_user(&pool, user_a).await;
    let opp_1 = create_test_opportunity(&pool).await;
    let opp_2 = create_test_opportunity(&pool).await;

    let mut tx = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx, user_a).await.unwrap();

    let now = Utc::now();
    let plan_1 = execution_repo::upsert_plan(
        &mut tx,
        &ExecutionPlan {
            id: Uuid::new_v4(),
            user_id: user_a,
            opportunity_id: opp_1,
            strategy_run_id: None,
            selected_concept_id: None,
            title: "Plan 1".to_string(),
            description: None,
            status: PlanStatus::NotStarted,
            start_date: None,
            target_completion_date: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();

    let plan_2 = execution_repo::upsert_plan(
        &mut tx,
        &ExecutionPlan {
            id: Uuid::new_v4(),
            user_id: user_a,
            opportunity_id: opp_2,
            strategy_run_id: None,
            selected_concept_id: None,
            title: "Plan 2".to_string(),
            description: None,
            status: PlanStatus::NotStarted,
            start_date: None,
            target_completion_date: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();

    // Empty plan must report 0.0% completion (never 100%)
    let empty_detail = execution_repo::get_plan_detail(&mut tx, user_a, plan_1.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(empty_detail.progress.total_tasks, 0);
    assert_eq!(empty_detail.progress.completion_percentage, 0.0);

    let ms_1 = execution_repo::create_milestone(
        &mut tx,
        &ExecutionMilestone {
            id: Uuid::new_v4(),
            execution_plan_id: plan_1.id,
            title: "Plan 1 Milestone".to_string(),
            description: None,
            sequence_order: 1,
            status: MilestoneStatus::NotStarted,
            target_date: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();

    let ms_2 = execution_repo::create_milestone(
        &mut tx,
        &ExecutionMilestone {
            id: Uuid::new_v4(),
            execution_plan_id: plan_2.id,
            title: "Plan 2 Milestone".to_string(),
            description: None,
            sequence_order: 1,
            status: MilestoneStatus::NotStarted,
            target_date: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();

    // Valid task on Plan 1 referencing Milestone 1
    let task_1 = execution_repo::create_task(
        &mut tx,
        &ExecutionTask {
            id: Uuid::new_v4(),
            execution_plan_id: plan_1.id,
            milestone_id: Some(ms_1.id),
            title: "Valid Task 1".to_string(),
            description: None,
            sequence_order: 1,
            status: TaskStatus::Todo,
            priority: TaskPriority::High,
            target_date: None,
            notes: None,
            reference_url: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();
    assert_eq!(task_1.milestone_id, Some(ms_1.id));
    tx.commit().await.unwrap();

    // Cross-plan milestone attachment must be rejected by composite FK fk_execution_tasks_milestone_plan
    let mut tx_err = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx_err, user_a).await.unwrap();
    let cross_plan_insert = execution_repo::create_task(
        &mut tx_err,
        &ExecutionTask {
            id: Uuid::new_v4(),
            execution_plan_id: plan_1.id,
            milestone_id: Some(ms_2.id),
            title: "Cross-plan Task".to_string(),
            description: None,
            sequence_order: 2,
            status: TaskStatus::Todo,
            priority: TaskPriority::Medium,
            target_date: None,
            notes: None,
            reference_url: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await;
    assert!(
        cross_plan_insert.is_err(),
        "Composite FK must reject attaching Plan 1 task to Plan 2 milestone"
    );
    tx_err.rollback().await.unwrap();

    // Add second task (unassigned) and complete task_1 -> progress must be 50.0%
    let mut tx2 = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx2, user_a).await.unwrap();
    let _task_2 = execution_repo::create_task(
        &mut tx2,
        &ExecutionTask {
            id: Uuid::new_v4(),
            execution_plan_id: plan_1.id,
            milestone_id: None,
            title: "Unassigned Task 2".to_string(),
            description: None,
            sequence_order: 2,
            status: TaskStatus::InProgress,
            priority: TaskPriority::Low,
            target_date: None,
            notes: None,
            reference_url: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();

    let updated_task_1 = execution_repo::update_task(
        &mut tx2,
        task_1.id,
        &UpdateTaskRequest {
            status: Some(TaskStatus::Completed),
            ..Default::default()
        },
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(updated_task_1.execution_plan_id, plan_1.id);
    assert_eq!(updated_task_1.milestone_id, Some(ms_1.id));

    let milestones = execution_repo::get_milestones_by_plan(&mut tx2, plan_1.id)
        .await
        .unwrap();
    let tasks = execution_repo::get_tasks_by_plan(&mut tx2, plan_1.id)
        .await
        .unwrap();
    let progress = calculate_execution_progress(plan_1.id, &milestones, &tasks);
    assert_eq!(progress.total_tasks, 2);
    assert_eq!(progress.completed_tasks, 1);
    assert_eq!(progress.in_progress_tasks, 1);
    assert_eq!(progress.completion_percentage, 50.0);
    tx2.commit().await.unwrap();
}

// =============================================================================
// C. Deletion Semantics & Cross-Tenant Strategy FK Enforcement
// =============================================================================

#[sqlx::test(migrations = "./migrations")]
async fn test_milestone_deletion_preserves_tasks_and_clears_only_milestone_id(pool: PgPool) {
    let user_a = Uuid::new_v4();
    create_test_user(&pool, user_a).await;
    let opp_id = create_test_opportunity(&pool).await;

    let mut tx = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx, user_a).await.unwrap();
    let now = Utc::now();

    let plan = execution_repo::upsert_plan(
        &mut tx,
        &ExecutionPlan {
            id: Uuid::new_v4(),
            user_id: user_a,
            opportunity_id: opp_id,
            strategy_run_id: None,
            selected_concept_id: None,
            title: "Deletion Semantics Plan".to_string(),
            description: None,
            status: PlanStatus::InProgress,
            start_date: None,
            target_completion_date: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();

    let milestone = execution_repo::create_milestone(
        &mut tx,
        &ExecutionMilestone {
            id: Uuid::new_v4(),
            execution_plan_id: plan.id,
            title: "Removable Milestone".to_string(),
            description: None,
            sequence_order: 1,
            status: MilestoneStatus::NotStarted,
            target_date: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();

    let task = execution_repo::create_task(
        &mut tx,
        &ExecutionTask {
            id: Uuid::new_v4(),
            execution_plan_id: plan.id,
            milestone_id: Some(milestone.id),
            title: "Task That Must Survive".to_string(),
            description: None,
            sequence_order: 1,
            status: TaskStatus::Completed,
            priority: TaskPriority::High,
            target_date: None,
            notes: Some("Keep notes".to_string()),
            reference_url: None,
            completed_at: Some(now),
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    // Delete the milestone in a fresh transaction and inspect persisted task state
    let mut tx_del = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx_del, user_a).await.unwrap();
    let deleted = execution_repo::delete_milestone(&mut tx_del, milestone.id)
        .await
        .unwrap();
    assert!(deleted);
    tx_del.commit().await.unwrap();

    let mut tx_check = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx_check, user_a).await.unwrap();
    let tasks = execution_repo::get_tasks_by_plan(&mut tx_check, plan.id)
        .await
        .unwrap();
    assert_eq!(tasks.len(), 1, "Task must survive milestone deletion");
    assert_eq!(tasks[0].id, task.id);
    assert_eq!(tasks[0].execution_plan_id, plan.id);
    assert_eq!(tasks[0].milestone_id, None);
    assert_eq!(tasks[0].status, TaskStatus::Completed);
    assert_eq!(tasks[0].notes.as_deref(), Some("Keep notes"));
    tx_check.commit().await.unwrap();
}

#[sqlx::test(migrations = "./migrations")]
async fn test_strategy_deletion_preserves_execution_plan_and_ownership(pool: PgPool) {
    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    create_test_user(&pool, user_a).await;
    create_test_user(&pool, user_b).await;
    let opp_a = create_test_opportunity(&pool).await;
    let opp_b = create_test_opportunity(&pool).await;

    let strat_a = seed_strategy_for_user(&pool, user_a, opp_a, &["concept-1"]).await;
    let strat_b = seed_strategy_for_user(&pool, user_b, opp_b, &["concept-1"]).await;

    // Cross-tenant strategy link must be rejected by composite FK fk_execution_plans_strategy_user_opp
    let mut tx_cross = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx_cross, user_a).await.unwrap();
    let now = Utc::now();
    let cross_res = execution_repo::upsert_plan(
        &mut tx_cross,
        &ExecutionPlan {
            id: Uuid::new_v4(),
            user_id: user_a,
            opportunity_id: opp_a,
            strategy_run_id: Some(strat_b.id),
            selected_concept_id: Some("concept-1".to_string()),
            title: "Hijacked Strategy Plan".to_string(),
            description: None,
            status: PlanStatus::NotStarted,
            start_date: None,
            target_completion_date: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await;
    assert!(
        cross_res.is_err(),
        "Composite FK must reject linking User A's plan to User B's strategy run"
    );
    tx_cross.rollback().await.unwrap();

    // Valid plan linked to User A's strategy run + child milestone & task
    let mut tx = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx, user_a).await.unwrap();
    let plan = execution_repo::upsert_plan(
        &mut tx,
        &ExecutionPlan {
            id: Uuid::new_v4(),
            user_id: user_a,
            opportunity_id: opp_a,
            strategy_run_id: Some(strat_a.id),
            selected_concept_id: Some("concept-1".to_string()),
            title: "Strategy Linked Plan".to_string(),
            description: None,
            status: PlanStatus::InProgress,
            start_date: None,
            target_completion_date: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();
    let ms = execution_repo::create_milestone(
        &mut tx,
        &ExecutionMilestone {
            id: Uuid::new_v4(),
            execution_plan_id: plan.id,
            title: "Surviving Milestone".to_string(),
            description: None,
            sequence_order: 1,
            status: MilestoneStatus::InProgress,
            target_date: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();
    let _task = execution_repo::create_task(
        &mut tx,
        &ExecutionTask {
            id: Uuid::new_v4(),
            execution_plan_id: plan.id,
            milestone_id: Some(ms.id),
            title: "Surviving Task".to_string(),
            description: None,
            sequence_order: 1,
            status: TaskStatus::Completed,
            priority: TaskPriority::Medium,
            target_date: None,
            notes: None,
            reference_url: None,
            completed_at: Some(now),
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    // Delete User A's strategy run directly in PostgreSQL
    sqlx::query("DELETE FROM public.strategy_runs WHERE id = $1")
        .bind(strat_a.id)
        .execute(&pool)
        .await
        .unwrap();

    // Verify execution plan, ownership fields, milestone, and task remain intact with strategy_run_id = NULL
    let mut tx_verify = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx_verify, user_a).await.unwrap();
    let detail = execution_repo::get_plan_detail(&mut tx_verify, user_a, plan.id)
        .await
        .unwrap()
        .expect("Execution plan must survive strategy_run deletion");
    assert_eq!(detail.plan.id, plan.id);
    assert_eq!(detail.plan.user_id, user_a);
    assert_eq!(detail.plan.opportunity_id, opp_a);
    assert_eq!(detail.plan.strategy_run_id, None);
    assert_eq!(detail.milestones.len(), 1);
    assert_eq!(detail.milestones[0].tasks.len(), 1);
    assert_eq!(detail.progress.completed_tasks, 1);
    tx_verify.commit().await.unwrap();
}

// =============================================================================
// D. RLS Tenant Isolation, Anonymous Restriction & Pooled Connection Hygiene
// =============================================================================

#[sqlx::test(migrations = "./migrations")]
async fn test_execution_rls_tenant_isolation_and_anonymous_restriction(pool: PgPool) {
    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    create_test_user(&pool, user_a).await;
    create_test_user(&pool, user_b).await;
    let opp_id = create_test_opportunity(&pool).await;

    // User A creates plan, milestone, and task under non-superuser hackforge_backend RLS
    let mut tx_a = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx_a, user_a).await.unwrap();
    let now = Utc::now();
    let plan_a = execution_repo::upsert_plan(
        &mut tx_a,
        &ExecutionPlan {
            id: Uuid::new_v4(),
            user_id: user_a,
            opportunity_id: opp_id,
            strategy_run_id: None,
            selected_concept_id: None,
            title: "User A Confidential Plan".to_string(),
            description: None,
            status: PlanStatus::InProgress,
            start_date: None,
            target_completion_date: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();
    let ms_a = execution_repo::create_milestone(
        &mut tx_a,
        &ExecutionMilestone {
            id: Uuid::new_v4(),
            execution_plan_id: plan_a.id,
            title: "User A Milestone".to_string(),
            description: None,
            sequence_order: 1,
            status: MilestoneStatus::NotStarted,
            target_date: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();
    let task_a = execution_repo::create_task(
        &mut tx_a,
        &ExecutionTask {
            id: Uuid::new_v4(),
            execution_plan_id: plan_a.id,
            milestone_id: Some(ms_a.id),
            title: "User A Task".to_string(),
            description: None,
            sequence_order: 1,
            status: TaskStatus::Todo,
            priority: TaskPriority::High,
            target_date: None,
            notes: None,
            reference_url: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await
    .unwrap();
    tx_a.commit().await.unwrap();

    // User B cannot read, update, delete, or insert into User A's plan, milestone, or task
    let mut tx_b = pool.begin().await.unwrap();
    set_transaction_identity(&mut tx_b, user_b).await.unwrap();

    assert!(execution_repo::get_plan_by_id(&mut tx_b, user_b, plan_a.id).await.unwrap().is_none());
    assert!(execution_repo::get_plan_detail(&mut tx_b, user_b, plan_a.id).await.unwrap().is_none());
    assert!(execution_repo::list_user_plans(&mut tx_b, user_b).await.unwrap().is_empty());
    assert!(
        execution_repo::update_plan_partial(
            &mut tx_b,
            user_b,
            plan_a.id,
            &UpdateExecutionPlanRequest {
                title: Some("Tampered".to_string()),
                ..Default::default()
            }
        )
        .await
        .unwrap()
        .is_none()
    );
    assert!(!execution_repo::delete_plan(&mut tx_b, user_b, plan_a.id).await.unwrap());
    assert!(execution_repo::get_milestones_by_plan(&mut tx_b, plan_a.id).await.unwrap().is_empty());
    assert!(execution_repo::get_tasks_by_plan(&mut tx_b, plan_a.id).await.unwrap().is_empty());
    assert!(
        execution_repo::update_task(
            &mut tx_b,
            task_a.id,
            &UpdateTaskRequest {
                status: Some(TaskStatus::Completed),
                ..Default::default()
            }
        )
        .await
        .unwrap()
        .is_none()
    );
    assert!(!execution_repo::delete_milestone(&mut tx_b, ms_a.id).await.unwrap());
    assert!(!execution_repo::delete_task(&mut tx_b, task_a.id).await.unwrap());

    // User B attempting to insert a task under User A's plan_a.id must be rejected by RLS
    let malicious_task = execution_repo::create_task(
        &mut tx_b,
        &ExecutionTask {
            id: Uuid::new_v4(),
            execution_plan_id: plan_a.id,
            milestone_id: None,
            title: "Malicious Task".to_string(),
            description: None,
            sequence_order: 2,
            status: TaskStatus::Todo,
            priority: TaskPriority::Low,
            target_date: None,
            notes: None,
            reference_url: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        },
    )
    .await;
    assert!(
        malicious_task.is_err(),
        "RLS must reject User B inserting a task into User A's plan"
    );
    tx_b.rollback().await.unwrap();

    // Anonymous role cannot query execution tables
    let mut tx_anon = pool.begin().await.unwrap();
    set_anonymous_transaction_identity(&mut tx_anon).await.unwrap();
    let anon_plans = sqlx::query("SELECT id FROM public.execution_plans")
        .fetch_all(&mut *tx_anon)
        .await;
    assert!(anon_plans.is_err(), "Anon role must not read execution_plans");
    tx_anon.rollback().await.unwrap();
}

#[sqlx::test(migrations = "./migrations")]
async fn test_execution_pooled_transaction_identity_cleanup(pool: PgPool) {
    let user_a = Uuid::new_v4();
    create_test_user(&pool, user_a).await;
    let opp_id = create_test_opportunity(&pool).await;

    // Seed Plan A under User A
    {
        let mut tx = pool.begin().await.unwrap();
        set_transaction_identity(&mut tx, user_a).await.unwrap();
        let now = Utc::now();
        execution_repo::upsert_plan(
            &mut tx,
            &ExecutionPlan {
                id: Uuid::new_v4(),
                user_id: user_a,
                opportunity_id: opp_id,
                strategy_run_id: None,
                selected_concept_id: None,
                title: "Pool Hygiene Plan".to_string(),
                description: None,
                status: PlanStatus::NotStarted,
                start_date: None,
                target_completion_date: None,
                created_at: now,
                updated_at: now,
            },
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
    }

    // Force a single-connection pool to prove physical connection reuse does not leak identity
    let single_conn_pool = PgPoolOptions::new()
        .max_connections(1)
        .connect_with((*pool.connect_options()).clone())
        .await
        .unwrap();

    // Tx 1: Establish User A identity and verify plan is visible
    {
        let mut tx1 = single_conn_pool.begin().await.unwrap();
        set_transaction_identity(&mut tx1, user_a).await.unwrap();
        let plans = execution_repo::list_user_plans(&mut tx1, user_a)
            .await
            .unwrap();
        assert_eq!(plans.len(), 1);
        tx1.commit().await.unwrap();
    }

    // Tx 2: Reuse exact same physical connection as hackforge_backend WITHOUT setting user identity
    {
        let mut tx2 = single_conn_pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE hackforge_backend")
            .execute(&mut *tx2)
            .await
            .unwrap();
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM public.execution_plans")
            .fetch_one(&mut *tx2)
            .await
            .unwrap();
        assert_eq!(
            count, 0,
            "Transaction-local identity must not leak across pooled connections"
        );
        tx2.rollback().await.unwrap();
    }
}
