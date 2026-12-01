//! # HackForge AI — Execution Workspace Domain Models & Logic
//!
//! Models, validation, state transitions, progress calculation, and
//! strategy-to-execution plan seeding for competitor project execution.

use crate::strategy::OpportunityStrategy;
use crate::DomainError;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Overall status of an execution plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PlanStatus {
    NotStarted,
    InProgress,
    Blocked,
    Completed,
    Archived,
}

impl PlanStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NotStarted => "NOT_STARTED",
            Self::InProgress => "IN_PROGRESS",
            Self::Blocked => "BLOCKED",
            Self::Completed => "COMPLETED",
            Self::Archived => "ARCHIVED",
        }
    }
}

impl std::str::FromStr for PlanStatus {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_uppercase().as_str() {
            "NOT_STARTED" => Ok(Self::NotStarted),
            "IN_PROGRESS" => Ok(Self::InProgress),
            "BLOCKED" => Ok(Self::Blocked),
            "COMPLETED" => Ok(Self::Completed),
            "ARCHIVED" => Ok(Self::Archived),
            other => Err(DomainError::Validation(format!(
                "Invalid PlanStatus '{other}'. Expected NOT_STARTED, IN_PROGRESS, BLOCKED, COMPLETED, or ARCHIVED."
            ))),
        }
    }
}

/// Status of an execution milestone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MilestoneStatus {
    NotStarted,
    InProgress,
    Blocked,
    Completed,
}

impl MilestoneStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NotStarted => "NOT_STARTED",
            Self::InProgress => "IN_PROGRESS",
            Self::Blocked => "BLOCKED",
            Self::Completed => "COMPLETED",
        }
    }
}

impl std::str::FromStr for MilestoneStatus {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_uppercase().as_str() {
            "NOT_STARTED" => Ok(Self::NotStarted),
            "IN_PROGRESS" => Ok(Self::InProgress),
            "BLOCKED" => Ok(Self::Blocked),
            "COMPLETED" => Ok(Self::Completed),
            other => Err(DomainError::Validation(format!(
                "Invalid MilestoneStatus '{other}'. Expected NOT_STARTED, IN_PROGRESS, BLOCKED, or COMPLETED."
            ))),
        }
    }
}

/// Status of an individual execution task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskStatus {
    Todo,
    InProgress,
    Blocked,
    Completed,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Todo => "TODO",
            Self::InProgress => "IN_PROGRESS",
            Self::Blocked => "BLOCKED",
            Self::Completed => "COMPLETED",
        }
    }
}

impl std::str::FromStr for TaskStatus {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_uppercase().as_str() {
            "TODO" => Ok(Self::Todo),
            "IN_PROGRESS" => Ok(Self::InProgress),
            "BLOCKED" => Ok(Self::Blocked),
            "COMPLETED" => Ok(Self::Completed),
            other => Err(DomainError::Validation(format!(
                "Invalid TaskStatus '{other}'. Expected TODO, IN_PROGRESS, BLOCKED, or COMPLETED."
            ))),
        }
    }
}

/// Priority tier of an execution task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskPriority {
    Low,
    Medium,
    High,
}

impl TaskPriority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::Medium => "MEDIUM",
            Self::High => "HIGH",
        }
    }
}

impl std::str::FromStr for TaskPriority {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_uppercase().as_str() {
            "LOW" => Ok(Self::Low),
            "MEDIUM" => Ok(Self::Medium),
            "HIGH" => Ok(Self::High),
            other => Err(DomainError::Validation(format!(
                "Invalid TaskPriority '{other}'. Expected LOW, MEDIUM, or HIGH."
            ))),
        }
    }
}

/// Persistent user-specific execution plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionPlan {
    pub id: Uuid,
    pub user_id: Uuid,
    pub opportunity_id: Uuid,
    pub strategy_run_id: Option<Uuid>,
    pub selected_concept_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub status: PlanStatus,
    pub start_date: Option<NaiveDate>,
    pub target_completion_date: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// High-level project milestone within an execution plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionMilestone {
    pub id: Uuid,
    pub execution_plan_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub sequence_order: i32,
    pub status: MilestoneStatus,
    pub target_date: Option<NaiveDate>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Actionable task or checklist item tied to an execution plan/milestone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionTask {
    pub id: Uuid,
    pub execution_plan_id: Uuid,
    pub milestone_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub sequence_order: i32,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub target_date: Option<NaiveDate>,
    pub notes: Option<String>,
    pub reference_url: Option<String>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Milestone with its nested child tasks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionMilestoneWithTasks {
    pub milestone: ExecutionMilestone,
    pub tasks: Vec<ExecutionTask>,
}

/// Deterministic progress calculation metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecutionProgress {
    pub plan_id: Uuid,
    pub total_tasks: i64,
    pub completed_tasks: i64,
    pub in_progress_tasks: i64,
    pub blocked_tasks: i64,
    pub todo_tasks: i64,
    pub completion_percentage: f64,
    pub total_milestones: i64,
    pub completed_milestones: i64,
    pub milestone_completion_percentage: f64,
    pub is_empty_plan: bool,
}

/// Complete detailed representation of an execution plan for frontend workspace rendering.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecutionPlanDetail {
    pub plan: ExecutionPlan,
    pub milestones: Vec<ExecutionMilestoneWithTasks>,
    pub unassigned_tasks: Vec<ExecutionTask>,
    pub progress: ExecutionProgress,
    pub opportunity_title: Option<String>,
    pub advisory_warnings: Vec<String>,
}

// -----------------------------------------------------------------------------
// Request Payloads
// -----------------------------------------------------------------------------

/// Payload for creating or initializing an execution plan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateExecutionPlanRequest {
    pub selected_concept_id: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub start_date: Option<NaiveDate>,
    pub target_completion_date: Option<NaiveDate>,
    #[serde(default = "default_true")]
    pub initialize_from_strategy: bool,
}

fn default_true() -> bool {
    true
}

impl CreateExecutionPlanRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        if let Some(ref title) = self.title {
            let trimmed = title.trim();
            if trimmed.is_empty() || trimmed.len() > 200 {
                return Err(DomainError::Validation(
                    "Field 'title' must be between 1 and 200 characters.".into(),
                ));
            }
        }
        if let (Some(start), Some(target)) = (self.start_date, self.target_completion_date) {
            if target < start {
                return Err(DomainError::Validation(
                    "Target completion date cannot precede start date.".into(),
                ));
            }
        }
        Ok(())
    }
}

/// Payload for partially updating an execution plan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateExecutionPlanRequest {
    pub title: Option<String>,
    pub description: Option<Option<String>>,
    pub status: Option<PlanStatus>,
    pub start_date: Option<Option<NaiveDate>>,
    pub target_completion_date: Option<Option<NaiveDate>>,
    pub selected_concept_id: Option<Option<String>>,
}

impl UpdateExecutionPlanRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.title.is_none()
            && self.description.is_none()
            && self.status.is_none()
            && self.start_date.is_none()
            && self.target_completion_date.is_none()
            && self.selected_concept_id.is_none()
        {
            return Err(DomainError::Validation(
                "PATCH request payload must contain at least one field to update.".into(),
            ));
        }

        if let Some(ref title) = self.title {
            let trimmed = title.trim();
            if trimmed.is_empty() || trimmed.len() > 200 {
                return Err(DomainError::Validation(
                    "Field 'title' must be between 1 and 200 characters.".into(),
                ));
            }
        }
        Ok(())
    }
}

/// Payload for creating a milestone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateMilestoneRequest {
    pub title: String,
    pub description: Option<String>,
    pub sequence_order: Option<i32>,
    pub target_date: Option<NaiveDate>,
}

impl CreateMilestoneRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        let trimmed = self.title.trim();
        if trimmed.is_empty() || trimmed.len() > 200 {
            return Err(DomainError::Validation(
                "Field 'title' must be between 1 and 200 characters.".into(),
            ));
        }
        if let Some(order) = self.sequence_order {
            if order < 0 {
                return Err(DomainError::Validation(
                    "Field 'sequence_order' must be non-negative.".into(),
                ));
            }
        }
        Ok(())
    }
}

/// Payload for updating a milestone.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateMilestoneRequest {
    pub title: Option<String>,
    pub description: Option<Option<String>>,
    pub sequence_order: Option<i32>,
    pub status: Option<MilestoneStatus>,
    pub target_date: Option<Option<NaiveDate>>,
}

impl UpdateMilestoneRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.title.is_none()
            && self.description.is_none()
            && self.sequence_order.is_none()
            && self.status.is_none()
            && self.target_date.is_none()
        {
            return Err(DomainError::Validation(
                "PATCH request payload must contain at least one field to update.".into(),
            ));
        }

        if let Some(ref title) = self.title {
            let trimmed = title.trim();
            if trimmed.is_empty() || trimmed.len() > 200 {
                return Err(DomainError::Validation(
                    "Field 'title' must be between 1 and 200 characters.".into(),
                ));
            }
        }
        if let Some(order) = self.sequence_order {
            if order < 0 {
                return Err(DomainError::Validation(
                    "Field 'sequence_order' must be non-negative.".into(),
                ));
            }
        }
        Ok(())
    }
}

/// Payload for creating a task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateTaskRequest {
    pub milestone_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub sequence_order: Option<i32>,
    pub priority: Option<TaskPriority>,
    pub target_date: Option<NaiveDate>,
    pub notes: Option<String>,
    pub reference_url: Option<String>,
}

impl CreateTaskRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        let trimmed = self.title.trim();
        if trimmed.is_empty() || trimmed.len() > 250 {
            return Err(DomainError::Validation(
                "Field 'title' must be between 1 and 250 characters.".into(),
            ));
        }
        if let Some(order) = self.sequence_order {
            if order < 0 {
                return Err(DomainError::Validation(
                    "Field 'sequence_order' must be non-negative.".into(),
                ));
            }
        }
        if let Some(ref url) = self.reference_url {
            validate_reference_url(url)?;
        }
        Ok(())
    }
}

/// Payload for updating a task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateTaskRequest {
    pub milestone_id: Option<Option<Uuid>>,
    pub title: Option<String>,
    pub description: Option<Option<String>>,
    pub sequence_order: Option<i32>,
    pub status: Option<TaskStatus>,
    pub priority: Option<TaskPriority>,
    pub target_date: Option<Option<NaiveDate>>,
    pub notes: Option<Option<String>>,
    pub reference_url: Option<Option<String>>,
}

impl UpdateTaskRequest {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.milestone_id.is_none()
            && self.title.is_none()
            && self.description.is_none()
            && self.sequence_order.is_none()
            && self.status.is_none()
            && self.priority.is_none()
            && self.target_date.is_none()
            && self.notes.is_none()
            && self.reference_url.is_none()
        {
            return Err(DomainError::Validation(
                "PATCH request payload must contain at least one field to update.".into(),
            ));
        }

        if let Some(ref title) = self.title {
            let trimmed = title.trim();
            if trimmed.is_empty() || trimmed.len() > 250 {
                return Err(DomainError::Validation(
                    "Field 'title' must be between 1 and 250 characters.".into(),
                ));
            }
        }
        if let Some(order) = self.sequence_order {
            if order < 0 {
                return Err(DomainError::Validation(
                    "Field 'sequence_order' must be non-negative.".into(),
                ));
            }
        }
        if let Some(Some(ref url)) = self.reference_url {
            validate_reference_url(url)?;
        }
        Ok(())
    }
}

fn validate_reference_url(url: &str) -> Result<(), DomainError> {
    let trimmed = url.trim();
    if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
        return Err(DomainError::Validation(
            "Field 'reference_url' must be a valid HTTP or HTTPS URL.".into(),
        ));
    }
    if trimmed.len() > 500 {
        return Err(DomainError::Validation(
            "Field 'reference_url' must not exceed 500 characters.".into(),
        ));
    }
    Ok(())
}

// -----------------------------------------------------------------------------
// Core Business Logic: Progress Calculation
// -----------------------------------------------------------------------------

/// Calculates deterministic execution progress from persisted milestones and tasks.
///
/// **Critical Invariants:**
/// - Empty plans (0 tasks) report 0.0% completion, NEVER 100%.
/// - Milestone completion does not fabricate completed tasks.
/// - Percentages are rounded to 1 decimal place.
pub fn calculate_execution_progress(
    plan_id: Uuid,
    milestones: &[ExecutionMilestone],
    tasks: &[ExecutionTask],
) -> ExecutionProgress {
    let total_tasks = tasks.len() as i64;
    let total_milestones = milestones.len() as i64;

    let mut completed_tasks = 0i64;
    let mut in_progress_tasks = 0i64;
    let mut blocked_tasks = 0i64;
    let mut todo_tasks = 0i64;

    for task in tasks {
        match task.status {
            TaskStatus::Completed => completed_tasks += 1,
            TaskStatus::InProgress => in_progress_tasks += 1,
            TaskStatus::Blocked => blocked_tasks += 1,
            TaskStatus::Todo => todo_tasks += 1,
        }
    }

    let completed_milestones = milestones
        .iter()
        .filter(|m| m.status == MilestoneStatus::Completed)
        .count() as i64;

    let completion_percentage = if total_tasks == 0 {
        0.0
    } else {
        ((completed_tasks as f64 / total_tasks as f64) * 1000.0).round() / 10.0
    };

    let milestone_completion_percentage = if total_milestones == 0 {
        0.0
    } else {
        ((completed_milestones as f64 / total_milestones as f64) * 1000.0).round() / 10.0
    };

    ExecutionProgress {
        plan_id,
        total_tasks,
        completed_tasks,
        in_progress_tasks,
        blocked_tasks,
        todo_tasks,
        completion_percentage,
        total_milestones,
        completed_milestones,
        milestone_completion_percentage,
        is_empty_plan: total_tasks == 0,
    }
}

// -----------------------------------------------------------------------------
// Strategy-to-Plan Seeding
// -----------------------------------------------------------------------------

/// Seeds proposed milestones and tasks from an existing evidence-grounded strategy run.
///
/// **Critical Invariants:**
/// - Generated tasks start with status `TODO`.
/// - Generated milestones start with status `NOT_STARTED`.
/// - Preserves concept alignment and roadmap objectives.
/// - No fabricated deadlines: target dates are left `None` unless confirmed by competitor.
pub fn seed_milestones_and_tasks_from_strategy(
    plan_id: Uuid,
    strategy: &OpportunityStrategy,
) -> (Vec<ExecutionMilestone>, Vec<ExecutionTask>) {
    let now = Utc::now();
    let mut milestones = Vec::new();
    let mut tasks = Vec::new();

    let mut order = 1;

    for roadmap_ms in &strategy.implementation_roadmap {
        let ms_id = Uuid::new_v4();
        let milestone = ExecutionMilestone {
            id: ms_id,
            execution_plan_id: plan_id,
            title: format!("{}: {}", roadmap_ms.phase, roadmap_ms.name),
            description: Some(format!(
                "Objective: {}. Deliverables: {}.",
                roadmap_ms.objective,
                roadmap_ms.deliverables.join(", ")
            )),
            sequence_order: order,
            status: MilestoneStatus::NotStarted,
            target_date: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        };
        milestones.push(milestone);
        order += 1;

        let mut task_order = 1;
        for task_title in &roadmap_ms.tasks {
            let task = ExecutionTask {
                id: Uuid::new_v4(),
                execution_plan_id: plan_id,
                milestone_id: Some(ms_id),
                title: task_title.clone(),
                description: Some(format!(
                    "Proposed in {} for acceptance criteria: {}",
                    roadmap_ms.phase,
                    roadmap_ms.acceptance_criteria.join("; ")
                )),
                sequence_order: task_order,
                status: TaskStatus::Todo,
                priority: TaskPriority::Medium,
                target_date: None,
                notes: Some("Proposed by Strategy Intelligence Engine. Confirm or modify as needed.".into()),
                reference_url: None,
                completed_at: None,
                created_at: now,
                updated_at: now,
            };
            tasks.push(task);
            task_order += 1;
        }
    }

    // Also add a dedicated submission readiness milestone if submission checklist items exist
    if !strategy.demo_and_submission.submission_checklist.is_empty() {
        let submission_ms_id = Uuid::new_v4();
        let submission_milestone = ExecutionMilestone {
            id: submission_ms_id,
            execution_plan_id: plan_id,
            title: "Phase: Submission & Demo Readiness".into(),
            description: Some("Organizer-required submission deliverables and verification checklist.".into()),
            sequence_order: order,
            status: MilestoneStatus::NotStarted,
            target_date: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        };
        milestones.push(submission_milestone);

        let mut sub_task_order = 1;
        for check_item in &strategy.demo_and_submission.submission_checklist {
            let task = ExecutionTask {
                id: Uuid::new_v4(),
                execution_plan_id: plan_id,
                milestone_id: Some(submission_ms_id),
                title: check_item.label.clone(),
                description: Some(format!(
                    "Key: {}. {}",
                    check_item.item_key,
                    check_item.verification_guidance
                )),
                sequence_order: sub_task_order,
                status: TaskStatus::Todo,
                priority: if check_item.is_mandatory {
                    TaskPriority::High
                } else {
                    TaskPriority::Medium
                },
                target_date: None,
                notes: Some("Organizer submission checklist item.".into()),
                reference_url: None,
                completed_at: None,
                created_at: now,
                updated_at: now,
            };
            tasks.push(task);
            sub_task_order += 1;
        }
    }

    (milestones, tasks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_plan_reports_zero_progress() {
        let plan_id = Uuid::new_v4();
        let progress = calculate_execution_progress(plan_id, &[], &[]);

        assert_eq!(progress.total_tasks, 0);
        assert_eq!(progress.completed_tasks, 0);
        assert_eq!(progress.completion_percentage, 0.0);
        assert!(progress.is_empty_plan);
    }

    #[test]
    fn test_progress_calculation_with_tasks() {
        let plan_id = Uuid::new_v4();
        let now = Utc::now();

        let ms = ExecutionMilestone {
            id: Uuid::new_v4(),
            execution_plan_id: plan_id,
            title: "M1".into(),
            description: None,
            sequence_order: 1,
            status: MilestoneStatus::InProgress,
            target_date: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        };

        let t1 = ExecutionTask {
            id: Uuid::new_v4(),
            execution_plan_id: plan_id,
            milestone_id: Some(ms.id),
            title: "Task 1".into(),
            description: None,
            sequence_order: 1,
            status: TaskStatus::Completed,
            priority: TaskPriority::High,
            target_date: None,
            notes: None,
            reference_url: None,
            completed_at: Some(now),
            created_at: now,
            updated_at: now,
        };

        let t2 = ExecutionTask {
            id: Uuid::new_v4(),
            execution_plan_id: plan_id,
            milestone_id: Some(ms.id),
            title: "Task 2".into(),
            description: None,
            sequence_order: 2,
            status: TaskStatus::InProgress,
            priority: TaskPriority::Medium,
            target_date: None,
            notes: None,
            reference_url: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        };

        let t3 = ExecutionTask {
            id: Uuid::new_v4(),
            execution_plan_id: plan_id,
            milestone_id: Some(ms.id),
            title: "Task 3".into(),
            description: None,
            sequence_order: 3,
            status: TaskStatus::Todo,
            priority: TaskPriority::Low,
            target_date: None,
            notes: None,
            reference_url: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        };

        let t4 = ExecutionTask {
            id: Uuid::new_v4(),
            execution_plan_id: plan_id,
            milestone_id: Some(ms.id),
            title: "Task 4".into(),
            description: None,
            sequence_order: 4,
            status: TaskStatus::Blocked,
            priority: TaskPriority::High,
            target_date: None,
            notes: None,
            reference_url: None,
            completed_at: None,
            created_at: now,
            updated_at: now,
        };

        let progress = calculate_execution_progress(plan_id, &[ms], &[t1, t2, t3, t4]);

        assert_eq!(progress.total_tasks, 4);
        assert_eq!(progress.completed_tasks, 1);
        assert_eq!(progress.in_progress_tasks, 1);
        assert_eq!(progress.todo_tasks, 1);
        assert_eq!(progress.blocked_tasks, 1);
        assert_eq!(progress.completion_percentage, 25.0);
        assert_eq!(progress.total_milestones, 1);
        assert_eq!(progress.completed_milestones, 0);
        assert!(!progress.is_empty_plan);
    }

    #[test]
    fn test_reference_url_validation() {
        assert!(validate_reference_url("https://github.com/project").is_ok());
        assert!(validate_reference_url("http://localhost:3000").is_ok());
        assert!(validate_reference_url("ftp://example.com").is_err());
        assert!(validate_reference_url("javascript:alert(1)").is_err());
    }

    #[test]
    fn test_date_range_validation() {
        let req = CreateExecutionPlanRequest {
            selected_concept_id: None,
            title: Some("Valid Plan".into()),
            description: None,
            start_date: Some(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()),
            target_completion_date: Some(NaiveDate::from_ymd_opt(2026, 11, 1).unwrap()),
            initialize_from_strategy: true,
        };
        assert!(req.validate().is_err());
    }
}
