//! # HackForge AI — Core Domain Crate
//!
//! This crate contains pure business domain models, invariants, and value objects.
//! It is strictly independent of transport protocols (Axum, HTTP), database drivers (SQLx),
//! and third-party AI provider SDKs.

pub mod auth;
pub mod eligibility;
pub mod execution;
pub mod matching;
pub mod opportunity;
pub mod profile;
pub mod strategy;

pub use auth::{AuthenticatedUser, JwtAlgorithm};
pub use eligibility::{
    calculate_age, evaluate_assessment, evaluate_assessment_with_policy, evaluate_rule,
    evaluate_rule_with_policy, AssessmentStatus, EligibilityAssessment, EligibilityRule,
    EvidenceEvaluationStatus, EvidencePolicy, PrivacyProfileSnapshot, RequirementFinding,
    RequirementOutcome, RuleCategory, RuleEvidenceFinding, RuleOperator,
};
pub use execution::{
    calculate_execution_progress, seed_milestones_and_tasks_from_strategy,
    CreateExecutionPlanRequest, CreateMilestoneRequest, CreateTaskRequest, ExecutionMilestone,
    ExecutionMilestoneWithTasks, ExecutionPlan, ExecutionPlanDetail, ExecutionProgress,
    ExecutionTask, MilestoneStatus, PlanStatus, TaskPriority, TaskStatus,
    UpdateExecutionPlanRequest, UpdateMilestoneRequest, UpdateTaskRequest,
};
pub use matching::{
    evaluate_available_time_fit, evaluate_context_fit, evaluate_experience_level_fit,
    evaluate_opportunity_match, evaluate_skills_overlap, evaluate_technology_overlap,
    extract_target_skills, normalize_tokens, FactorDataStatus, FactorScoreBreakdown,
    MatchConfidence, MatchEligibilityContext, OpportunityMatchScore, MATCHING_ALGORITHM_VERSION,
};
pub use opportunity::{
    CreateEvidenceRequest, CreateOpportunityRequest, CreateSourceRequest, Opportunity,
    OpportunityCategory, OpportunityDetail, OpportunityFormat, OpportunityListQuery,
    OpportunitySort, OpportunityStatus, OpportunitySummary, RequirementEvidence,
    SaveOpportunityRequest, SavedOpportunity, SavedOpportunityItem, SourceType,
    SourceVerificationStatus, UpdateOpportunityRequest,
};
pub use profile::{
    CreateProfileRequest, DegreeLevel, ExperienceLevel, UpdateProfileRequest, UserProfile,
};
pub use strategy::{
    generate_deterministic_strategy, ArchitectureModule, DemoSubmissionStrategy,
    DifferentiationAnalysis, GenerationMode, ImplementationMilestone, InformationProvenance,
    MvpDefinition, MvpFeature, OpportunityRequirementClaim, OpportunityStrategy,
    OpportunityUnderstanding, ProjectConcept, RequirementCoverageItem, RequirementCoverageStatus,
    RiskItem, RiskLikelihood, RiskSeverity, SubmissionChecklistItem, TechnicalArchitecture,
    STRATEGY_ALGORITHM_VERSION,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Application deployment environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Environment {
    Development,
    Staging,
    Production,
}

impl Environment {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Development => "development",
            Self::Staging => "staging",
            Self::Production => "production",
        }
    }
}

impl std::str::FromStr for Environment {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "development" | "dev" => Ok(Self::Development),
            "staging" | "stage" => Ok(Self::Staging),
            "production" | "prod" => Ok(Self::Production),
            other => Err(DomainError::InvalidEnvironment(other.to_string())),
        }
    }
}

/// Service liveness status for health reporting.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ServiceHealth {
    pub status: &'static str,
    pub service: &'static str,
}

impl Default for ServiceHealth {
    fn default() -> Self {
        Self {
            status: "ok",
            service: "hackforge-api",
        }
    }
}

/// Core domain errors.
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    #[error(
        "Invalid environment specified: '{0}'. Expected 'development', 'staging', or 'production'."
    )]
    InvalidEnvironment(String),

    #[error("Validation error: {0}")]
    Validation(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_environment_parsing() {
        assert_eq!(
            Environment::from_str("development").unwrap(),
            Environment::Development
        );
        assert_eq!(
            Environment::from_str("prod").unwrap(),
            Environment::Production
        );
        assert_eq!(
            Environment::from_str("staging").unwrap(),
            Environment::Staging
        );
        assert!(Environment::from_str("invalid_env").is_err());
    }

    #[test]
    fn test_service_health_default() {
        let health = ServiceHealth::default();
        assert_eq!(health.status, "ok");
        assert_eq!(health.service, "hackforge-api");
    }
}
