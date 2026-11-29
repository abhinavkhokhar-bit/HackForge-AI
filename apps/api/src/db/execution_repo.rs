//! # Database Repository for Execution Workspace
//!
//! Handles plans, milestones, and tasks under transaction-scoped PostgreSQL Row-Level Security (RLS).

use crate::db::DbError;
use chrono::Utc;
use domain::execution::{
    calculate_execution_progress, ExecutionMilestone, ExecutionMilestoneWithTasks, ExecutionPlan,
    ExecutionPlanDetail, ExecutionProgress, ExecutionTask, MilestoneStatus, PlanStatus,
    TaskPriority, TaskStatus, UpdateExecutionPlanRequest, UpdateMilestoneRequest, UpdateTaskRequest,
};
use sqlx::{Postgres, Row, Transaction};
use std::str::FromStr;
use uuid::Uuid;

// -----------------------------------------------------------------------------
// Execution Plans
// -----------------------------------------------------------------------------

/// Creates or upserts an execution plan for a user and opportunity.
pub async fn upsert_plan(
    tx: &mut Transaction<'_, Postgres>,
    plan: &ExecutionPlan,
) -> Result<ExecutionPlan, DbError> {
    let row = sqlx::query(
        r#"
        INSERT INTO public.execution_plans (
            id, user_id, opportunity_id, strategy_run_id, selected_concept_id,
            title, description, status, start_date, target_completion_date,
            created_at, updated_at
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11
        )
        ON CONFLICT (user_id, opportunity_id) DO UPDATE SET
            strategy_run_id = COALESCE(EXCLUDED.strategy_run_id, public.execution_plans.strategy_run_id),
            selected_concept_id = COALESCE(EXCLUDED.selected_concept_id, public.execution_plans.selected_concept_id),
            title = EXCLUDED.title,
            description = COALESCE(EXCLUDED.description, public.execution_plans.description),
            status = EXCLUDED.status,
            start_date = COALESCE(EXCLUDED.start_date, public.execution_plans.start_date),
            target_completion_date = COALESCE(EXCLUDED.target_completion_date, public.execution_plans.target_completion_date),
            updated_at = EXCLUDED.updated_at
        RETURNING
            id, user_id, opportunity_id, strategy_run_id, selected_concept_id,
            title, description, status, start_date, target_completion_date,
            created_at, updated_at
        "#,
    )
    .bind(plan.id)
    .bind(plan.user_id)
    .bind(plan.opportunity_id)
    .bind(plan.strategy_run_id)
    .bind(&plan.selected_concept_id)
    .bind(&plan.title)
    .bind(&plan.description)
    .bind(plan.status.as_str())
    .bind(plan.start_date)
    .bind(plan.target_completion_date)
    .bind(plan.created_at)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to upsert execution plan");
        DbError::QueryError
    })?;

    map_plan_row(&row)
}

/// Retrieves an execution plan by its ID for the authenticated user under RLS.
pub async fn get_plan_by_id(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    plan_id: Uuid,
) -> Result<Option<ExecutionPlan>, DbError> {
    let row_opt = sqlx::query(
        r#"
        SELECT
            id, user_id, opportunity_id, strategy_run_id, selected_concept_id,
            title, description, status, start_date, target_completion_date,
            created_at, updated_at
        FROM public.execution_plans
        WHERE id = $1 AND user_id = $2
        "#,
    )
    .bind(plan_id)
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to fetch execution plan by ID");
        DbError::QueryError
    })?;

    match row_opt {
        Some(row) => Ok(Some(map_plan_row(&row)?)),
        None => Ok(None),
    }
}

/// Retrieves an execution plan by opportunity ID for the authenticated user under RLS.
pub async fn get_plan_by_opportunity_id(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    opportunity_id: Uuid,
) -> Result<Option<ExecutionPlan>, DbError> {
    let row_opt = sqlx::query(
        r#"
        SELECT
            id, user_id, opportunity_id, strategy_run_id, selected_concept_id,
            title, description, status, start_date, target_completion_date,
            created_at, updated_at
        FROM public.execution_plans
        WHERE opportunity_id = $1 AND user_id = $2
        "#,
    )
    .bind(opportunity_id)
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to fetch execution plan by opportunity ID");
        DbError::QueryError
    })?;

    match row_opt {
        Some(row) => Ok(Some(map_plan_row(&row)?)),
        None => Ok(None),
    }
}

/// Lists all execution plans for the authenticated user.
pub async fn list_user_plans(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
) -> Result<Vec<ExecutionPlan>, DbError> {
    let rows = sqlx::query(
        r#"
        SELECT
            id, user_id, opportunity_id, strategy_run_id, selected_concept_id,
            title, description, status, start_date, target_completion_date,
            created_at, updated_at
        FROM public.execution_plans
        WHERE user_id = $1
        ORDER BY updated_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to list user execution plans");
        DbError::QueryError
    })?;

    let mut plans = Vec::new();
    for row in rows {
        plans.push(map_plan_row(&row)?);
    }
    Ok(plans)
}

/// Partially updates an execution plan.
pub async fn update_plan_partial(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    plan_id: Uuid,
    payload: &UpdateExecutionPlanRequest,
) -> Result<Option<ExecutionPlan>, DbError> {
    let mut builder = sqlx::QueryBuilder::<Postgres>::new("UPDATE public.execution_plans SET updated_at = NOW()");

    if let Some(ref title) = payload.title {
        builder.push(", title = ").push_bind(title);
    }
    if let Some(ref desc_opt) = payload.description {
        builder.push(", description = ").push_bind(desc_opt.as_deref());
    }
    if let Some(status) = payload.status {
        builder.push(", status = ").push_bind(status.as_str());
    }
    if let Some(ref start_opt) = payload.start_date {
        builder.push(", start_date = ").push_bind(*start_opt);
    }
    if let Some(ref target_opt) = payload.target_completion_date {
        builder.push(", target_completion_date = ").push_bind(*target_opt);
    }
    if let Some(ref concept_opt) = payload.selected_concept_id {
        builder.push(", selected_concept_id = ").push_bind(concept_opt.as_deref());
    }

    builder.push(" WHERE id = ").push_bind(plan_id);
    builder.push(" AND user_id = ").push_bind(user_id);
    builder.push(
        r#"
        RETURNING
            id, user_id, opportunity_id, strategy_run_id, selected_concept_id,
            title, description, status, start_date, target_completion_date,
            created_at, updated_at
        "#,
    );

    let query = builder.build();
    let row_opt = query.fetch_optional(&mut **tx).await.map_err(|e| {
        tracing::error!(error = %e, "Failed to update execution plan");
        DbError::QueryError
    })?;

    match row_opt {
        Some(row) => Ok(Some(map_plan_row(&row)?)),
        None => Ok(None),
    }
}

/// Deletes an execution plan by ID. Cascades to milestones and tasks.
pub async fn delete_plan(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    plan_id: Uuid,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        r#"
        DELETE FROM public.execution_plans
        WHERE id = $1 AND user_id = $2
        "#,
    )
    .bind(plan_id)
    .bind(user_id)
    .execute(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to delete execution plan");
        DbError::QueryError
    })?;

    Ok(res.rows_affected() > 0)
}

// -----------------------------------------------------------------------------
// Execution Milestones
// -----------------------------------------------------------------------------

/// Creates a new milestone.
pub async fn create_milestone(
    tx: &mut Transaction<'_, Postgres>,
    milestone: &ExecutionMilestone,
) -> Result<ExecutionMilestone, DbError> {
    let row = sqlx::query(
        r#"
        INSERT INTO public.execution_milestones (
            id, execution_plan_id, title, description, sequence_order,
            status, target_date, completed_at, created_at, updated_at
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $9
        )
        RETURNING
            id, execution_plan_id, title, description, sequence_order,
            status, target_date, completed_at, created_at, updated_at
        "#,
    )
    .bind(milestone.id)
    .bind(milestone.execution_plan_id)
    .bind(&milestone.title)
    .bind(&milestone.description)
    .bind(milestone.sequence_order)
    .bind(milestone.status.as_str())
    .bind(milestone.target_date)
    .bind(milestone.completed_at)
    .bind(milestone.created_at)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to insert execution milestone");
        DbError::QueryError
    })?;

    map_milestone_row(&row)
}

/// Inserts a batch of milestones.
pub async fn create_milestones_batch(
    tx: &mut Transaction<'_, Postgres>,
    milestones: &[ExecutionMilestone],
) -> Result<(), DbError> {
    for ms in milestones {
        create_milestone(tx, ms).await?;
    }
    Ok(())
}

/// Retrieves all milestones for an execution plan ordered by sequence_order.
pub async fn get_milestones_by_plan(
    tx: &mut Transaction<'_, Postgres>,
    plan_id: Uuid,
) -> Result<Vec<ExecutionMilestone>, DbError> {
    let rows = sqlx::query(
        r#"
        SELECT
            id, execution_plan_id, title, description, sequence_order,
            status, target_date, completed_at, created_at, updated_at
        FROM public.execution_milestones
        WHERE execution_plan_id = $1
        ORDER BY sequence_order ASC, created_at ASC
        "#,
    )
    .bind(plan_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to fetch milestones for plan");
        DbError::QueryError
    })?;

    let mut milestones = Vec::new();
    for row in rows {
        milestones.push(map_milestone_row(&row)?);
    }
    Ok(milestones)
}

/// Partially updates an execution milestone.
pub async fn update_milestone(
    tx: &mut Transaction<'_, Postgres>,
    milestone_id: Uuid,
    payload: &UpdateMilestoneRequest,
) -> Result<Option<ExecutionMilestone>, DbError> {
    let mut builder = sqlx::QueryBuilder::<Postgres>::new("UPDATE public.execution_milestones SET updated_at = NOW()");

    if let Some(ref title) = payload.title {
        builder.push(", title = ").push_bind(title);
    }
    if let Some(ref desc_opt) = payload.description {
        builder.push(", description = ").push_bind(desc_opt.as_deref());
    }
    if let Some(order) = payload.sequence_order {
        builder.push(", sequence_order = ").push_bind(order);
    }
    if let Some(status) = payload.status {
        builder.push(", status = ").push_bind(status.as_str());
        if status == MilestoneStatus::Completed {
            builder.push(", completed_at = COALESCE(completed_at, NOW())");
        } else {
            builder.push(", completed_at = NULL");
        }
    }
    if let Some(ref target_opt) = payload.target_date {
        builder.push(", target_date = ").push_bind(*target_opt);
    }

    builder.push(" WHERE id = ").push_bind(milestone_id);
    builder.push(
        r#"
        RETURNING
            id, execution_plan_id, title, description, sequence_order,
            status, target_date, completed_at, created_at, updated_at
        "#,
    );

    let query = builder.build();
    let row_opt = query.fetch_optional(&mut **tx).await.map_err(|e| {
        tracing::error!(error = %e, "Failed to update execution milestone");
        DbError::QueryError
    })?;

    match row_opt {
        Some(row) => Ok(Some(map_milestone_row(&row)?)),
        None => Ok(None),
    }
}

/// Deletes an execution milestone.
pub async fn delete_milestone(
    tx: &mut Transaction<'_, Postgres>,
    milestone_id: Uuid,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        r#"
        DELETE FROM public.execution_milestones
        WHERE id = $1
        "#,
    )
    .bind(milestone_id)
    .execute(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to delete execution milestone");
        DbError::QueryError
    })?;

    Ok(res.rows_affected() > 0)
}

// -----------------------------------------------------------------------------
// Execution Tasks
// -----------------------------------------------------------------------------

/// Creates a new execution task.
pub async fn create_task(
    tx: &mut Transaction<'_, Postgres>,
    task: &ExecutionTask,
) -> Result<ExecutionTask, DbError> {
    let row = sqlx::query(
        r#"
        INSERT INTO public.execution_tasks (
            id, execution_plan_id, milestone_id, title, description,
            sequence_order, status, priority, target_date, notes,
            reference_url, completed_at, created_at, updated_at
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $13
        )
        RETURNING
            id, execution_plan_id, milestone_id, title, description,
            sequence_order, status, priority, target_date, notes,
            reference_url, completed_at, created_at, updated_at
        "#,
    )
    .bind(task.id)
    .bind(task.execution_plan_id)
    .bind(task.milestone_id)
    .bind(&task.title)
    .bind(&task.description)
    .bind(task.sequence_order)
    .bind(task.status.as_str())
    .bind(task.priority.as_str())
    .bind(task.target_date)
    .bind(&task.notes)
    .bind(&task.reference_url)
    .bind(task.completed_at)
    .bind(task.created_at)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to insert execution task");
        DbError::QueryError
    })?;

    map_task_row(&row)
}

/// Inserts a batch of tasks.
pub async fn create_tasks_batch(
    tx: &mut Transaction<'_, Postgres>,
    tasks: &[ExecutionTask],
) -> Result<(), DbError> {
    for t in tasks {
        create_task(tx, t).await?;
    }
    Ok(())
}

/// Retrieves all tasks for an execution plan ordered by sequence_order.
pub async fn get_tasks_by_plan(
    tx: &mut Transaction<'_, Postgres>,
    plan_id: Uuid,
) -> Result<Vec<ExecutionTask>, DbError> {
    let rows = sqlx::query(
        r#"
        SELECT
            id, execution_plan_id, milestone_id, title, description,
            sequence_order, status, priority, target_date, notes,
            reference_url, completed_at, created_at, updated_at
        FROM public.execution_tasks
        WHERE execution_plan_id = $1
        ORDER BY sequence_order ASC, created_at ASC
        "#,
    )
    .bind(plan_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to fetch tasks for plan");
        DbError::QueryError
    })?;

    let mut tasks = Vec::new();
    for row in rows {
        tasks.push(map_task_row(&row)?);
    }
    Ok(tasks)
}

/// Partially updates an execution task.
pub async fn update_task(
    tx: &mut Transaction<'_, Postgres>,
    task_id: Uuid,
    payload: &UpdateTaskRequest,
) -> Result<Option<ExecutionTask>, DbError> {
    let mut builder = sqlx::QueryBuilder::<Postgres>::new("UPDATE public.execution_tasks SET updated_at = NOW()");

    if let Some(ref ms_opt) = payload.milestone_id {
        builder.push(", milestone_id = ").push_bind(*ms_opt);
    }
    if let Some(ref title) = payload.title {
        builder.push(", title = ").push_bind(title);
    }
    if let Some(ref desc_opt) = payload.description {
        builder.push(", description = ").push_bind(desc_opt.as_deref());
    }
    if let Some(order) = payload.sequence_order {
        builder.push(", sequence_order = ").push_bind(order);
    }
    if let Some(status) = payload.status {
        builder.push(", status = ").push_bind(status.as_str());
        if status == TaskStatus::Completed {
            builder.push(", completed_at = COALESCE(completed_at, NOW())");
        } else {
            builder.push(", completed_at = NULL");
        }
    }
    if let Some(priority) = payload.priority {
        builder.push(", priority = ").push_bind(priority.as_str());
    }
    if let Some(ref target_opt) = payload.target_date {
        builder.push(", target_date = ").push_bind(*target_opt);
    }
    if let Some(ref notes_opt) = payload.notes {
        builder.push(", notes = ").push_bind(notes_opt.as_deref());
    }
    if let Some(ref url_opt) = payload.reference_url {
        builder.push(", reference_url = ").push_bind(url_opt.as_deref());
    }

    builder.push(" WHERE id = ").push_bind(task_id);
    builder.push(
        r#"
        RETURNING
            id, execution_plan_id, milestone_id, title, description,
            sequence_order, status, priority, target_date, notes,
            reference_url, completed_at, created_at, updated_at
        "#,
    );

    let query = builder.build();
    let row_opt = query.fetch_optional(&mut **tx).await.map_err(|e| {
        tracing::error!(error = %e, "Failed to update execution task");
        DbError::QueryError
    })?;

    match row_opt {
        Some(row) => Ok(Some(map_task_row(&row)?)),
        None => Ok(None),
    }
}

/// Deletes an execution task.
pub async fn delete_task(
    tx: &mut Transaction<'_, Postgres>,
    task_id: Uuid,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        r#"
        DELETE FROM public.execution_tasks
        WHERE id = $1
        "#,
    )
    .bind(task_id)
    .execute(&mut **tx)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "Failed to delete execution task");
        DbError::QueryError
    })?;

    Ok(res.rows_affected() > 0)
}

// -----------------------------------------------------------------------------
// Detailed Plan Assembler
// -----------------------------------------------------------------------------

/// Assembles complete ExecutionPlanDetail including grouped milestones, tasks,
/// deterministic progress, opportunity metadata, and advisory warnings.
pub async fn get_plan_detail(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    plan_id: Uuid,
) -> Result<Option<ExecutionPlanDetail>, DbError> {
    let plan = match get_plan_by_id(tx, user_id, plan_id).await? {
        Some(p) => p,
        None => return Ok(None),
    };

    let milestones = get_milestones_by_plan(tx, plan.id).await?;
    let tasks = get_tasks_by_plan(tx, plan.id).await?;

    let progress = calculate_execution_progress(plan.id, &milestones, &tasks);

    // Group tasks by milestone
    let mut milestone_map = std::collections::HashMap::new();
    let mut unassigned_tasks = Vec::new();

    for task in tasks {
        if let Some(ms_id) = task.milestone_id {
            milestone_map
                .entry(ms_id)
                .or_insert_with(Vec::new)
                .push(task);
        } else {
            unassigned_tasks.push(task);
        }
    }

    let mut milestone_details = Vec::new();
    for ms in milestones {
        let ms_tasks = milestone_map.remove(&ms.id).unwrap_or_default();
        milestone_details.push(ExecutionMilestoneWithTasks {
            milestone: ms,
            tasks: ms_tasks,
        });
    }

    // Fetch opportunity title for context
    let opp_title: Option<String> = sqlx::query_scalar(
        r#"SELECT title FROM public.opportunities WHERE id = $1"#,
    )
    .bind(plan.opportunity_id)
    .fetch_optional(&mut **tx)
    .await
    .unwrap_or(None);

    let mut advisory_warnings = Vec::new();
    if plan.strategy_run_id.is_none() {
        advisory_warnings.push("This execution plan was initialized without an active strategy run. Roadmaps and milestones were self-defined.".into());
    }

    Ok(Some(ExecutionPlanDetail {
        plan,
        milestones: milestone_details,
        unassigned_tasks,
        progress,
        opportunity_title: opp_title,
        advisory_warnings,
    }))
}

// -----------------------------------------------------------------------------
// Mapping Helpers
// -----------------------------------------------------------------------------

fn map_plan_row(row: &sqlx::postgres::PgRow) -> Result<ExecutionPlan, DbError> {
    let status_str: String = row.try_get("status").map_err(|_| DbError::QueryError)?;
    let status = PlanStatus::from_str(&status_str).map_err(|_| DbError::QueryError)?;

    Ok(ExecutionPlan {
        id: row.try_get("id").map_err(|_| DbError::QueryError)?,
        user_id: row.try_get("user_id").map_err(|_| DbError::QueryError)?,
        opportunity_id: row.try_get("opportunity_id").map_err(|_| DbError::QueryError)?,
        strategy_run_id: row.try_get("strategy_run_id").map_err(|_| DbError::QueryError)?,
        selected_concept_id: row.try_get("selected_concept_id").map_err(|_| DbError::QueryError)?,
        title: row.try_get("title").map_err(|_| DbError::QueryError)?,
        description: row.try_get("description").map_err(|_| DbError::QueryError)?,
        status,
        start_date: row.try_get("start_date").map_err(|_| DbError::QueryError)?,
        target_completion_date: row.try_get("target_completion_date").map_err(|_| DbError::QueryError)?,
        created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
        updated_at: row.try_get("updated_at").map_err(|_| DbError::QueryError)?,
    })
}

fn map_milestone_row(row: &sqlx::postgres::PgRow) -> Result<ExecutionMilestone, DbError> {
    let status_str: String = row.try_get("status").map_err(|_| DbError::QueryError)?;
    let status = MilestoneStatus::from_str(&status_str).map_err(|_| DbError::QueryError)?;

    Ok(ExecutionMilestone {
        id: row.try_get("id").map_err(|_| DbError::QueryError)?,
        execution_plan_id: row.try_get("execution_plan_id").map_err(|_| DbError::QueryError)?,
        title: row.try_get("title").map_err(|_| DbError::QueryError)?,
        description: row.try_get("description").map_err(|_| DbError::QueryError)?,
        sequence_order: row.try_get("sequence_order").map_err(|_| DbError::QueryError)?,
        status,
        target_date: row.try_get("target_date").map_err(|_| DbError::QueryError)?,
        completed_at: row.try_get("completed_at").map_err(|_| DbError::QueryError)?,
        created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
        updated_at: row.try_get("updated_at").map_err(|_| DbError::QueryError)?,
    })
}

fn map_task_row(row: &sqlx::postgres::PgRow) -> Result<ExecutionTask, DbError> {
    let status_str: String = row.try_get("status").map_err(|_| DbError::QueryError)?;
    let status = TaskStatus::from_str(&status_str).map_err(|_| DbError::QueryError)?;

    let priority_str: String = row.try_get("priority").map_err(|_| DbError::QueryError)?;
    let priority = TaskPriority::from_str(&priority_str).map_err(|_| DbError::QueryError)?;

    Ok(ExecutionTask {
        id: row.try_get("id").map_err(|_| DbError::QueryError)?,
        execution_plan_id: row.try_get("execution_plan_id").map_err(|_| DbError::QueryError)?,
        milestone_id: row.try_get("milestone_id").map_err(|_| DbError::QueryError)?,
        title: row.try_get("title").map_err(|_| DbError::QueryError)?,
        description: row.try_get("description").map_err(|_| DbError::QueryError)?,
        sequence_order: row.try_get("sequence_order").map_err(|_| DbError::QueryError)?,
        status,
        priority,
        target_date: row.try_get("target_date").map_err(|_| DbError::QueryError)?,
        notes: row.try_get("notes").map_err(|_| DbError::QueryError)?,
        reference_url: row.try_get("reference_url").map_err(|_| DbError::QueryError)?,
        completed_at: row.try_get("completed_at").map_err(|_| DbError::QueryError)?,
        created_at: row.try_get("created_at").map_err(|_| DbError::QueryError)?,
        updated_at: row.try_get("updated_at").map_err(|_| DbError::QueryError)?,
    })
}
