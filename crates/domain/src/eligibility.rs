//! Deterministic, evidence-backed eligibility assessment engine.
//!
//! Evaluates competitor profiles against opportunity eligibility rules with zero LLM dependence.
//! Critical invariant: Missing, unknown, ambiguous, stale, or unsupported information
//! must NEVER be interpreted as satisfying a requirement.

use crate::profile::{DegreeLevel, ExperienceLevel, UserProfile};
use crate::DomainError;
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;
use uuid::Uuid;

/// Rule category matching the database constraint in public.eligibility_rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleCategory {
    CountryRestriction,
    AgeLimit,
    StudentStatus,
    GraduationYear,
    DegreeLevel,
    TeamSize,
    SkillTechnology,
    ExperienceLevel,
    FormatAttendance,
    HardwareSoftware,
    PriorCodeIp,
    Custom,
}

impl RuleCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CountryRestriction => "country_restriction",
            Self::AgeLimit => "age_limit",
            Self::StudentStatus => "student_status",
            Self::GraduationYear => "graduation_year",
            Self::DegreeLevel => "degree_level",
            Self::TeamSize => "team_size",
            Self::SkillTechnology => "skill_technology",
            Self::ExperienceLevel => "experience_level",
            Self::FormatAttendance => "format_attendance",
            Self::HardwareSoftware => "hardware_software",
            Self::PriorCodeIp => "prior_code_ip",
            Self::Custom => "custom",
        }
    }
}

impl FromStr for RuleCategory {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "country_restriction" => Ok(Self::CountryRestriction),
            "age_limit" => Ok(Self::AgeLimit),
            "student_status" => Ok(Self::StudentStatus),
            "graduation_year" => Ok(Self::GraduationYear),
            "degree_level" => Ok(Self::DegreeLevel),
            "team_size" => Ok(Self::TeamSize),
            "skill_technology" => Ok(Self::SkillTechnology),
            "experience_level" => Ok(Self::ExperienceLevel),
            "format_attendance" => Ok(Self::FormatAttendance),
            "hardware_software" => Ok(Self::HardwareSoftware),
            "prior_code_ip" => Ok(Self::PriorCodeIp),
            "custom" => Ok(Self::Custom),
            other => Err(DomainError::Validation(format!(
                "Invalid rule_category: '{other}'"
            ))),
        }
    }
}

/// Comparison operator matching public.eligibility_rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleOperator {
    Equals,
    NotEquals,
    InSet,
    NotInSet,
    Gte,
    Lte,
    Between,
    BooleanFlag,
    Contains,
    AllOf,
    AnyOf,
}

impl RuleOperator {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Equals => "equals",
            Self::NotEquals => "not_equals",
            Self::InSet => "in_set",
            Self::NotInSet => "not_in_set",
            Self::Gte => "gte",
            Self::Lte => "lte",
            Self::Between => "between",
            Self::BooleanFlag => "boolean_flag",
            Self::Contains => "contains",
            Self::AllOf => "all_of",
            Self::AnyOf => "any_of",
        }
    }
}

impl FromStr for RuleOperator {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "equals" => Ok(Self::Equals),
            "not_equals" => Ok(Self::NotEquals),
            "in_set" => Ok(Self::InSet),
            "not_in_set" => Ok(Self::NotInSet),
            "gte" => Ok(Self::Gte),
            "lte" => Ok(Self::Lte),
            "between" => Ok(Self::Between),
            "boolean_flag" => Ok(Self::BooleanFlag),
            "contains" => Ok(Self::Contains),
            "all_of" => Ok(Self::AllOf),
            "any_of" => Ok(Self::AnyOf),
            other => Err(DomainError::Validation(format!(
                "Invalid rule_operator: '{other}'"
            ))),
        }
    }
}

/// Individual requirement evaluation outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RequirementOutcome {
    Satisfied,
    NotSatisfied,
    Unknown,
    NeedsManualReview,
}

impl RequirementOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Satisfied => "SATISFIED",
            Self::NotSatisfied => "NOT_SATISFIED",
            Self::Unknown => "UNKNOWN",
            Self::NeedsManualReview => "NEEDS_MANUAL_REVIEW",
        }
    }
}

/// Overall eligibility assessment status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AssessmentStatus {
    Eligible,
    Ineligible,
    NeedsVerification,
}

impl AssessmentStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Eligible => "ELIGIBLE",
            Self::Ineligible => "INELIGIBLE",
            Self::NeedsVerification => "NEEDS_VERIFICATION",
        }
    }
}

impl FromStr for AssessmentStatus {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_uppercase().as_str() {
            "ELIGIBLE" => Ok(Self::Eligible),
            "INELIGIBLE" => Ok(Self::Ineligible),
            "NEEDS_VERIFICATION" => Ok(Self::NeedsVerification),
            other => Err(DomainError::Validation(format!(
                "Invalid assessment status: '{other}'"
            ))),
        }
    }
}

/// Status of requirement evidence validation and freshness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvidenceEvaluationStatus {
    VerifiedFresh,
    MissingEvidence,
    StaleEvidence,
    LowConfidence,
    InvalidSource,
    ContradictoryEvidence,
}

impl EvidenceEvaluationStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::VerifiedFresh => "VERIFIED_FRESH",
            Self::MissingEvidence => "MISSING_EVIDENCE",
            Self::StaleEvidence => "STALE_EVIDENCE",
            Self::LowConfidence => "LOW_CONFIDENCE",
            Self::InvalidSource => "INVALID_SOURCE",
            Self::ContradictoryEvidence => "CONTRADICTORY_EVIDENCE",
        }
    }
}

/// Configurable evidence-freshness and trustworthiness policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidencePolicy {
    /// Maximum allowed age in days for evidence verification relative to assessment date (default: 180 days).
    pub max_evidence_age_days: i64,
    /// Disallows evidence with confidence "low" or "unconfirmed" from satisfying mandatory rules without review.
    pub require_trusted_confidence: bool,
    /// Requires a valid canonical source URL to be attached.
    pub require_valid_source_url: bool,
}

impl Default for EvidencePolicy {
    fn default() -> Self {
        Self {
            max_evidence_age_days: 180, // 6 months standard freshness cutoff
            require_trusted_confidence: true,
            require_valid_source_url: true,
        }
    }
}

impl EvidencePolicy {
    /// Audits an individual evidence item against freshness and trust requirements.
    pub fn audit_item(&self, ev: &RuleEvidenceFinding, eval_time: DateTime<Utc>) -> Result<(), EvidenceEvaluationStatus> {
        if self.require_valid_source_url {
            match &ev.source_url {
                Some(url) if !url.trim().is_empty() => {}
                _ => return Err(EvidenceEvaluationStatus::InvalidSource),
            }
        }

        if let Some(ref status) = ev.source_verification_status {
            if status == "rejected" {
                return Err(EvidenceEvaluationStatus::InvalidSource);
            }
        }

        if self.require_trusted_confidence {
            let conf = ev.confidence_level.trim().to_lowercase();
            if conf == "low" || conf == "unconfirmed" {
                return Err(EvidenceEvaluationStatus::LowConfidence);
            }
        }

        let age_days = (eval_time - ev.verified_at).num_days();
        if age_days < 0 || age_days > self.max_evidence_age_days {
            return Err(EvidenceEvaluationStatus::StaleEvidence);
        }

        Ok(())
    }

    /// Evaluates the overall evidence status for a collection of evidence findings attached to a rule.
    pub fn evaluate_evidence_set(
        &self,
        evidence: &[RuleEvidenceFinding],
        eval_time: DateTime<Utc>,
    ) -> (EvidenceEvaluationStatus, Option<String>) {
        if evidence.is_empty() {
            return (
                EvidenceEvaluationStatus::MissingEvidence,
                Some("No primary verification evidence attached for this requirement".to_string()),
            );
        }

        // Check if there is any evidence item that passes the audit
        let mut first_err = None;
        let mut valid_count = 0;

        for ev in evidence {
            match self.audit_item(ev, eval_time) {
                Ok(()) => valid_count += 1,
                Err(status) => {
                    if first_err.is_none() {
                        let msg = match status {
                            EvidenceEvaluationStatus::StaleEvidence => {
                                let days = (eval_time - ev.verified_at).num_days();
                                format!("Evidence is stale (verified {days} days ago, exceeding {}-day policy limit)", self.max_evidence_age_days)
                            }
                            EvidenceEvaluationStatus::LowConfidence => {
                                format!("Evidence confidence level '{}' is below required threshold", ev.confidence_level)
                            }
                            EvidenceEvaluationStatus::InvalidSource => {
                                "Evidence source is invalid, rejected, or missing canonical URL".to_string()
                            }
                            _ => "Evidence did not satisfy trust policy".to_string(),
                        };
                        first_err = Some((status, msg));
                    }
                }
            }
        }

        if valid_count > 0 {
            (EvidenceEvaluationStatus::VerifiedFresh, None)
        } else {
            let (status, reason) = first_err.unwrap_or((
                EvidenceEvaluationStatus::MissingEvidence,
                "No valid evidence found".to_string(),
            ));
            (status, Some(reason))
        }
    }
}

/// Eligibility rule definition loaded from database.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EligibilityRule {
    pub id: Uuid,
    pub opportunity_id: Uuid,
    pub rule_category: RuleCategory,
    pub rule_operator: RuleOperator,
    pub expected_value: serde_json::Value,
    pub is_mandatory: bool,
    pub description: String,
    pub created_at: DateTime<Utc>,
}

/// Evidence excerpt linked to a requirement evaluation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleEvidenceFinding {
    pub evidence_id: Uuid,
    pub source_id: Uuid,
    pub source_url: Option<String>,
    pub source_title: Option<String>,
    #[serde(default)]
    pub source_verification_status: Option<String>,
    pub verbatim_text: String,
    pub section_reference: Option<String>,
    pub confidence_level: String,
    pub verified_at: DateTime<Utc>,
}

/// Detailed evaluation finding for a single requirement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequirementFinding {
    pub rule_id: Uuid,
    pub rule_category: RuleCategory,
    pub description: String,
    pub is_mandatory: bool,
    pub outcome: RequirementOutcome,
    pub reason: String,
    pub missing_fields: Vec<String>,
    pub evidence: Vec<RuleEvidenceFinding>,
    pub has_evidence: bool,
    pub evidence_status: EvidenceEvaluationStatus,
}

/// Sanitized, privacy-preserving competitor profile snapshot.
/// Excludes sensitive PII such as full names, exact birth dates, portfolio links, and handles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivacyProfileSnapshot {
    pub country_code: String,
    pub derived_age_years: u32,
    pub is_student: bool,
    pub graduation_year: Option<i32>,
    pub degree_level: Option<String>,
    pub experience_level: String,
    pub evaluated_skill_count: usize,
}

impl PrivacyProfileSnapshot {
    pub fn from_profile(profile: &UserProfile, eval_date: NaiveDate) -> Self {
        Self {
            country_code: profile.country_code.clone(),
            derived_age_years: calculate_age(profile.birth_date, eval_date),
            is_student: profile.is_student,
            graduation_year: profile.graduation_year,
            degree_level: profile.degree_level.map(|d| d.as_str().to_string()),
            experience_level: profile.experience_level.as_str().to_string(),
            evaluated_skill_count: profile.skills.len() + profile.primary_technologies.len(),
        }
    }
}

/// Complete persisted eligibility assessment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EligibilityAssessment {
    pub id: Uuid,
    pub user_id: Uuid,
    pub opportunity_id: Uuid,
    pub status: AssessmentStatus,
    pub summary_reason: String,
    pub detailed_findings: Vec<RequirementFinding>,
    pub evaluated_at: DateTime<Utc>,
    pub profile_snapshot: serde_json::Value,
}

/// Calculates exact age in complete years given a birth date and evaluation date.
/// Handles leap year February 29 birthdays correctly.
pub fn calculate_age(birth_date: NaiveDate, evaluation_date: NaiveDate) -> u32 {
    if birth_date > evaluation_date {
        return 0;
    }

    let mut age = evaluation_date.year() - birth_date.year();

    // Check if the birthday has occurred yet in the evaluation year
    let (b_month, b_day) = (birth_date.month(), birth_date.day());
    let (e_month, e_day) = (evaluation_date.month(), evaluation_date.day());

    if (e_month, e_day) < (b_month, b_day) {
        age -= 1;
    }

    if age < 0 {
        0
    } else {
        age as u32
    }
}

/// Helper converting ExperienceLevel to a comparative ordinal score (1..=4).
fn experience_rank(level: ExperienceLevel) -> u8 {
    match level {
        ExperienceLevel::Beginner => 1,
        ExperienceLevel::Intermediate => 2,
        ExperienceLevel::Advanced => 3,
        ExperienceLevel::Expert => 4,
    }
}

/// Evaluates a single eligibility rule against a competitor's profile using default evidence policy.
/// Strictly adheres to deterministic evaluation without guessing or default-satisfaction.
pub fn evaluate_rule(
    rule: &EligibilityRule,
    evidence: &[RuleEvidenceFinding],
    profile: &UserProfile,
    evaluation_date: NaiveDate,
) -> RequirementFinding {
    let now = Utc::now();
    evaluate_rule_with_policy(
        rule,
        evidence,
        profile,
        evaluation_date,
        now,
        &EvidencePolicy::default(),
    )
}

/// Evaluates a single eligibility rule against a competitor's profile with an explicit evidence policy.
pub fn evaluate_rule_with_policy(
    rule: &EligibilityRule,
    evidence: &[RuleEvidenceFinding],
    profile: &UserProfile,
    evaluation_date: NaiveDate,
    evaluation_time: DateTime<Utc>,
    policy: &EvidencePolicy,
) -> RequirementFinding {
    let mut missing_fields = Vec::new();
    let has_evidence = !evidence.is_empty();
    let (evidence_status, evidence_issue) = policy.evaluate_evidence_set(evidence, evaluation_time);

    let (mut outcome, mut reason) = match rule.rule_category {
        RuleCategory::CountryRestriction => evaluate_country_rule(rule, profile, &mut missing_fields),
        RuleCategory::AgeLimit => evaluate_age_rule(rule, profile, evaluation_date, &mut missing_fields),
        RuleCategory::StudentStatus => evaluate_student_rule(rule, profile, &mut missing_fields),
        RuleCategory::GraduationYear => evaluate_graduation_year_rule(rule, profile, &mut missing_fields),
        RuleCategory::DegreeLevel => evaluate_degree_level_rule(rule, profile, &mut missing_fields),
        RuleCategory::TeamSize => evaluate_team_size_rule(rule, &mut missing_fields),
        RuleCategory::SkillTechnology => evaluate_skill_rule(rule, profile, &mut missing_fields),
        RuleCategory::ExperienceLevel => evaluate_experience_rule(rule, profile, &mut missing_fields),
        RuleCategory::FormatAttendance => (
            RequirementOutcome::NeedsManualReview,
            "Format and attendance rules (in-person check-in, timezone commitments) require competitor manual verification.".to_string(),
        ),
        RuleCategory::HardwareSoftware => (
            RequirementOutcome::NeedsManualReview,
            "Hardware or specialized software prerequisites require competitor self-attestation.".to_string(),
        ),
        RuleCategory::PriorCodeIp => (
            RequirementOutcome::NeedsManualReview,
            "Original work, prior code restrictions, and open-source IP terms require organizer and competitor manual review.".to_string(),
        ),
        RuleCategory::Custom => (
            RequirementOutcome::NeedsManualReview,
            "Custom or discretionary organizer requirement cannot be safely evaluated automatically.".to_string(),
        ),
    };

    // Conservative evidence integrity enforcement:
    // If the rule is mandatory and profile attributes meet criteria (outcome == Satisfied),
    // but the supporting evidence is missing, stale, low-confidence, or lacks a valid source:
    // Missing or untrusted evidence must NEVER support a confident ELIGIBLE result.
    // Downgrade mandatory requirement to NeedsManualReview.
    if rule.is_mandatory && outcome == RequirementOutcome::Satisfied {
        if evidence_status != EvidenceEvaluationStatus::VerifiedFresh {
            outcome = RequirementOutcome::NeedsManualReview;
            let issue_desc = evidence_issue
                .as_deref()
                .unwrap_or("Evidence verification requirements not met");
            reason = format!(
                "{reason} [Verification Blocked: Mandatory requirement lacks verified fresh evidence ({issue_desc}). Organizer manual review required.]"
            );
        }
    } else if let Some(ref issue_desc) = evidence_issue {
        reason = format!("{reason} [Evidence Notice: {issue_desc}]");
    }

    RequirementFinding {
        rule_id: rule.id,
        rule_category: rule.rule_category,
        description: rule.description.clone(),
        is_mandatory: rule.is_mandatory,
        outcome,
        reason,
        missing_fields,
        evidence: evidence.to_vec(),
        has_evidence,
        evidence_status,
    }
}

fn evaluate_country_rule(
    rule: &EligibilityRule,
    profile: &UserProfile,
    missing: &mut Vec<String>,
) -> (RequirementOutcome, String) {
    let country = profile.country_code.trim();
    if country.is_empty() {
        missing.push("country_code".to_string());
        return (
            RequirementOutcome::Unknown,
            "Country code is missing in competitor profile.".to_string(),
        );
    }

    let upper_country = country.to_uppercase();

    match rule.rule_operator {
        RuleOperator::InSet => {
            // Expected list of allowed countries
            let countries = extract_string_array(&rule.expected_value, "countries");
            if countries.is_empty() {
                return (
                    RequirementOutcome::NeedsManualReview,
                    "Country restriction list is unspecified in rule configuration.".to_string(),
                );
            }
            if countries.iter().any(|c| c.to_uppercase() == upper_country) {
                (
                    RequirementOutcome::Satisfied,
                    format!("Country '{upper_country}' is in the permitted participants list."),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Country '{upper_country}' is not among the eligible participant countries."),
                )
            }
        }
        RuleOperator::NotInSet => {
            // Expected list of prohibited/excluded countries
            let countries = extract_string_array(&rule.expected_value, "prohibited_countries");
            if countries.iter().any(|c| c.to_uppercase() == upper_country) {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Country '{upper_country}' is on the restricted/sanctioned territory list."),
                )
            } else {
                (
                    RequirementOutcome::Satisfied,
                    format!("Country '{upper_country}' is not restricted."),
                )
            }
        }
        RuleOperator::Equals => {
            let target = extract_string(&rule.expected_value, "country");
            if target.is_empty() {
                return (
                    RequirementOutcome::NeedsManualReview,
                    "Target country is unspecified in rule configuration.".to_string(),
                );
            }
            if target.to_uppercase() == upper_country {
                (
                    RequirementOutcome::Satisfied,
                    format!("Competitor country matches required country '{upper_country}'."),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Competitor country '{upper_country}' does not match required country '{target}'."),
                )
            }
        }
        RuleOperator::NotEquals => {
            let target = extract_string(&rule.expected_value, "country");
            if target.to_uppercase() == upper_country {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Country '{upper_country}' is excluded by rule."),
                )
            } else {
                (
                    RequirementOutcome::Satisfied,
                    format!("Country '{upper_country}' satisfies exclusion criteria."),
                )
            }
        }
        _ => (
            RequirementOutcome::NeedsManualReview,
            format!("Unsupported operator '{:?}' for country restriction.", rule.rule_operator),
        ),
    }
}

fn evaluate_age_rule(
    rule: &EligibilityRule,
    profile: &UserProfile,
    evaluation_date: NaiveDate,
    _missing: &mut Vec<String>,
) -> (RequirementOutcome, String) {
    let age = calculate_age(profile.birth_date, evaluation_date);

    let min_age = rule.expected_value.get("min_age").and_then(|v| v.as_u64()).map(|v| v as u32);
    let max_age = rule.expected_value.get("max_age").and_then(|v| v.as_u64()).map(|v| v as u32);

    match rule.rule_operator {
        RuleOperator::Gte => {
            let threshold = match min_age {
                Some(t) => t,
                None => {
                    return (
                        RequirementOutcome::NeedsManualReview,
                        "Minimum age parameter is missing in rule configuration.".to_string(),
                    );
                }
            };
            if age >= threshold {
                (
                    RequirementOutcome::Satisfied,
                    format!("Competitor age ({age}) meets minimum age requirement of {threshold} years."),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Competitor age ({age}) is below minimum requirement of {threshold} years."),
                )
            }
        }
        RuleOperator::Lte => {
            let threshold = match max_age {
                Some(t) => t,
                None => {
                    return (
                        RequirementOutcome::NeedsManualReview,
                        "Maximum age parameter is missing in rule configuration.".to_string(),
                    );
                }
            };
            if age <= threshold {
                (
                    RequirementOutcome::Satisfied,
                    format!("Competitor age ({age}) meets maximum age limit of {threshold} years."),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Competitor age ({age}) exceeds maximum allowed age of {threshold} years."),
                )
            }
        }
        RuleOperator::Between => {
            let (min, max) = match (min_age, max_age) {
                (Some(min), Some(max)) => (min, max),
                _ => {
                    return (
                        RequirementOutcome::NeedsManualReview,
                        "Age range parameters (min_age, max_age) are incomplete in rule.".to_string(),
                    );
                }
            };
            if age >= min && age <= max {
                (
                    RequirementOutcome::Satisfied,
                    format!("Competitor age ({age}) is within permitted range [{min}, {max}]."),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Competitor age ({age}) is outside required range [{min}, {max}]."),
                )
            }
        }
        _ => (
            RequirementOutcome::NeedsManualReview,
            format!("Unsupported operator '{:?}' for age rule.", rule.rule_operator),
        ),
    }
}

fn evaluate_student_rule(
    rule: &EligibilityRule,
    profile: &UserProfile,
    _missing: &mut Vec<String>,
) -> (RequirementOutcome, String) {
    let requires_student = rule
        .expected_value
        .get("required")
        .or_else(|| rule.expected_value.get("is_student"))
        .and_then(|v| v.as_bool())
        .unwrap_or(true);

    if requires_student {
        if profile.is_student {
            (
                RequirementOutcome::Satisfied,
                "Competitor profile confirms active student status.".to_string(),
            )
        } else {
            (
                RequirementOutcome::NotSatisfied,
                "Competition is restricted to students; competitor is not designated as a student.".to_string(),
            )
        }
    } else {
        if !profile.is_student {
            (
                RequirementOutcome::Satisfied,
                "Non-student requirement satisfied.".to_string(),
            )
        } else {
            (
                RequirementOutcome::NotSatisfied,
                "Opportunity is restricted to non-students/professionals.".to_string(),
            )
        }
    }
}

fn evaluate_graduation_year_rule(
    rule: &EligibilityRule,
    profile: &UserProfile,
    missing: &mut Vec<String>,
) -> (RequirementOutcome, String) {
    let grad_year = match profile.graduation_year {
        Some(y) => y,
        None => {
            missing.push("graduation_year".to_string());
            return (
                RequirementOutcome::Unknown,
                "Graduation year is not specified in competitor profile.".to_string(),
            );
        }
    };

    let min_year = rule.expected_value.get("min_year").and_then(|v| v.as_i64()).map(|v| v as i32);
    let max_year = rule.expected_value.get("max_year").and_then(|v| v.as_i64()).map(|v| v as i32);
    let target_year = rule.expected_value.get("year").and_then(|v| v.as_i64()).map(|v| v as i32);

    match rule.rule_operator {
        RuleOperator::Between => {
            let (min, max) = match (min_year, max_year) {
                (Some(min), Some(max)) => (min, max),
                _ => {
                    return (
                        RequirementOutcome::NeedsManualReview,
                        "Graduation year range parameters (min_year, max_year) are incomplete.".to_string(),
                    );
                }
            };
            if grad_year >= min && grad_year <= max {
                (
                    RequirementOutcome::Satisfied,
                    format!("Graduation year ({grad_year}) falls within permitted range [{min}, {max}]."),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Graduation year ({grad_year}) is outside permitted range [{min}, {max}]."),
                )
            }
        }
        RuleOperator::Gte => {
            let min = match min_year.or(target_year) {
                Some(m) => m,
                None => {
                    return (
                        RequirementOutcome::NeedsManualReview,
                        "Minimum graduation year parameter is missing.".to_string(),
                    );
                }
            };
            if grad_year >= min {
                (
                    RequirementOutcome::Satisfied,
                    format!("Graduation year ({grad_year}) satisfies minimum expected year of {min}."),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Graduation year ({grad_year}) is prior to minimum expected year of {min}."),
                )
            }
        }
        RuleOperator::Lte => {
            let max = match max_year.or(target_year) {
                Some(m) => m,
                None => {
                    return (
                        RequirementOutcome::NeedsManualReview,
                        "Maximum graduation year parameter is missing.".to_string(),
                    );
                }
            };
            if grad_year <= max {
                (
                    RequirementOutcome::Satisfied,
                    format!("Graduation year ({grad_year}) satisfies maximum expected year of {max}."),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Graduation year ({grad_year}) exceeds maximum expected year of {max}."),
                )
            }
        }
        RuleOperator::Equals => {
            let target = match target_year.or(min_year) {
                Some(t) => t,
                None => {
                    return (
                        RequirementOutcome::NeedsManualReview,
                        "Target graduation year parameter is missing.".to_string(),
                    );
                }
            };
            if grad_year == target {
                (
                    RequirementOutcome::Satisfied,
                    format!("Graduation year matches required year {target}."),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Graduation year ({grad_year}) does not match required year {target}."),
                )
            }
        }
        _ => (
            RequirementOutcome::NeedsManualReview,
            format!("Unsupported operator '{:?}' for graduation year.", rule.rule_operator),
        ),
    }
}

fn evaluate_degree_level_rule(
    rule: &EligibilityRule,
    profile: &UserProfile,
    missing: &mut Vec<String>,
) -> (RequirementOutcome, String) {
    let degree = match profile.degree_level {
        Some(d) => d,
        None => {
            missing.push("degree_level".to_string());
            return (
                RequirementOutcome::Unknown,
                "Degree level is not specified in competitor profile.".to_string(),
            );
        }
    };

    let degree_str = degree.as_str().to_lowercase();

    match rule.rule_operator {
        RuleOperator::InSet => {
            let allowed = extract_string_array(&rule.expected_value, "degree_levels");
            if allowed.is_empty() {
                return (
                    RequirementOutcome::NeedsManualReview,
                    "Allowed degree levels are unspecified in rule.".to_string(),
                );
            }
            if allowed.iter().any(|d| d.to_lowercase() == degree_str) {
                (
                    RequirementOutcome::Satisfied,
                    format!("Degree level '{degree_str}' is permitted."),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Degree level '{degree_str}' is not among eligible degree levels."),
                )
            }
        }
        RuleOperator::Equals => {
            let target = extract_string(&rule.expected_value, "degree_level");
            if target.is_empty() {
                return (
                    RequirementOutcome::NeedsManualReview,
                    "Target degree level is unspecified in rule.".to_string(),
                );
            }
            if target.to_lowercase() == degree_str {
                (
                    RequirementOutcome::Satisfied,
                    format!("Degree level matches required '{degree_str}'."),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Degree level '{degree_str}' does not match required '{target}'."),
                )
            }
        }
        _ => (
            RequirementOutcome::NeedsManualReview,
            format!("Unsupported operator '{:?}' for degree level.", rule.rule_operator),
        ),
    }
}

fn evaluate_team_size_rule(
    _rule: &EligibilityRule,
    missing: &mut Vec<String>,
) -> (RequirementOutcome, String) {
    // Competitor profile alone represents an individual; team composition is external
    missing.push("team_size".to_string());
    (
        RequirementOutcome::Unknown,
        "Team size context is not specified in user profile; verify team composition upon registration.".to_string(),
    )
}

fn evaluate_skill_rule(
    rule: &EligibilityRule,
    profile: &UserProfile,
    missing: &mut Vec<String>,
) -> (RequirementOutcome, String) {
    if profile.skills.is_empty() && profile.primary_technologies.is_empty() {
        missing.push("skills".to_string());
        return (
            RequirementOutcome::Unknown,
            "No skills or primary technologies listed in competitor profile.".to_string(),
        );
    }

    let all_skills: Vec<String> = profile
        .skills
        .iter()
        .chain(profile.primary_technologies.iter())
        .map(|s| s.trim().to_lowercase())
        .collect();

    let target_skills = extract_string_array(&rule.expected_value, "skills");
    let single_tech = extract_string(&rule.expected_value, "technology");

    let required_set: Vec<String> = if !target_skills.is_empty() {
        target_skills.into_iter().map(|s| s.to_lowercase()).collect()
    } else if !single_tech.is_empty() {
        vec![single_tech.to_lowercase()]
    } else {
        return (
            RequirementOutcome::NeedsManualReview,
            "Required skills or technologies are unspecified in rule configuration.".to_string(),
        );
    };

    match rule.rule_operator {
        RuleOperator::Contains | RuleOperator::AnyOf => {
            let matched: Vec<&String> = required_set
                .iter()
                .filter(|req| all_skills.contains(req))
                .collect();
            if !matched.is_empty() {
                (
                    RequirementOutcome::Satisfied,
                    format!("Profile includes matching technology/skill: {}.", matched[0]),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Profile does not include any of the expected skills: {:?}.", required_set),
                )
            }
        }
        RuleOperator::AllOf => {
            let missing_reqs: Vec<&String> = required_set
                .iter()
                .filter(|req| !all_skills.contains(req))
                .collect();
            if missing_reqs.is_empty() {
                (
                    RequirementOutcome::Satisfied,
                    format!("Profile includes all required skills: {:?}.", required_set),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!("Profile is missing mandatory skills: {:?}.", missing_reqs),
                )
            }
        }
        _ => (
            RequirementOutcome::NeedsManualReview,
            format!("Unsupported operator '{:?}' for skills evaluation.", rule.rule_operator),
        ),
    }
}

fn evaluate_experience_rule(
    rule: &EligibilityRule,
    profile: &UserProfile,
    _missing: &mut Vec<String>,
) -> (RequirementOutcome, String) {
    let competitor_rank = experience_rank(profile.experience_level);

    let min_level_str = extract_string(&rule.expected_value, "min_level");
    if min_level_str.is_empty() {
        return (
            RequirementOutcome::NeedsManualReview,
            "Minimum experience level is unspecified in rule configuration.".to_string(),
        );
    }

    let required_level = match ExperienceLevel::from_str(&min_level_str) {
        Ok(l) => l,
        Err(_) => {
            return (
                RequirementOutcome::NeedsManualReview,
                format!("Unrecognized experience level '{min_level_str}' in rule."),
            );
        }
    };

    let required_rank = experience_rank(required_level);

    match rule.rule_operator {
        RuleOperator::Gte => {
            if competitor_rank >= required_rank {
                (
                    RequirementOutcome::Satisfied,
                    format!(
                        "Competitor experience level '{}' meets or exceeds minimum requirement '{}'.",
                        profile.experience_level.as_str(),
                        min_level_str
                    ),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!(
                        "Competitor experience level '{}' does not meet required minimum '{}'.",
                        profile.experience_level.as_str(),
                        min_level_str
                    ),
                )
            }
        }
        RuleOperator::Equals => {
            if competitor_rank == required_rank {
                (
                    RequirementOutcome::Satisfied,
                    format!("Competitor experience level matches '{}'.", min_level_str),
                )
            } else {
                (
                    RequirementOutcome::NotSatisfied,
                    format!(
                        "Competitor experience level '{}' does not match required '{}'.",
                        profile.experience_level.as_str(),
                        min_level_str
                    ),
                )
            }
        }
        _ => (
            RequirementOutcome::NeedsManualReview,
            format!("Unsupported operator '{:?}' for experience level.", rule.rule_operator),
        ),
    }
}

/// Helper extracting an array of strings from a JSON object field.
fn extract_string_array(val: &serde_json::Value, key: &str) -> Vec<String> {
    if let Some(arr) = val.get(key).and_then(|v| v.as_array()) {
        arr.iter()
            .filter_map(|item| item.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        Vec::new()
    }
}

/// Helper extracting a single string from a JSON object field.
fn extract_string(val: &serde_json::Value, key: &str) -> String {
    val.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Evaluates all eligibility rules for an opportunity against a competitor profile using default evidence policy.
///
/// Precedence Invariants:
/// 1. If rules is empty -> NEEDS_VERIFICATION (never ELIGIBLE without criteria).
/// 2. If ANY mandatory rule is NOT_SATISFIED -> INELIGIBLE (dominating any other outcome).
/// 3. If ANY mandatory rule is UNKNOWN or NEEDS_MANUAL_REVIEW -> NEEDS_VERIFICATION.
/// 4. If all mandatory rules are SATISFIED -> ELIGIBLE (optional failures/unknowns do NOT disqualify).
/// 5. Privacy invariant: profile_snapshot stores only sanitized PrivacyProfileSnapshot attributes.
pub fn evaluate_assessment(
    user_id: Uuid,
    opportunity_id: Uuid,
    rules: &[EligibilityRule],
    evidence_map: &HashMap<Uuid, Vec<RuleEvidenceFinding>>,
    profile: &UserProfile,
    evaluated_at: DateTime<Utc>,
) -> EligibilityAssessment {
    evaluate_assessment_with_policy(
        user_id,
        opportunity_id,
        rules,
        evidence_map,
        profile,
        evaluated_at,
        &EvidencePolicy::default(),
    )
}

/// Evaluates all eligibility rules with an explicit EvidencePolicy.
pub fn evaluate_assessment_with_policy(
    user_id: Uuid,
    opportunity_id: Uuid,
    rules: &[EligibilityRule],
    evidence_map: &HashMap<Uuid, Vec<RuleEvidenceFinding>>,
    profile: &UserProfile,
    evaluated_at: DateTime<Utc>,
    policy: &EvidencePolicy,
) -> EligibilityAssessment {
    let evaluation_date = evaluated_at.date_naive();
    let privacy_snapshot = PrivacyProfileSnapshot::from_profile(profile, evaluation_date);

    if rules.is_empty() {
        return EligibilityAssessment {
            id: Uuid::new_v4(),
            user_id,
            opportunity_id,
            status: AssessmentStatus::NeedsVerification,
            summary_reason: "No eligibility rules are registered for this opportunity. Organizer verification required."
                .to_string(),
            detailed_findings: Vec::new(),
            evaluated_at,
            profile_snapshot: serde_json::to_value(&privacy_snapshot).unwrap_or_default(),
        };
    }

    let mut findings = Vec::with_capacity(rules.len());
    let mut mandatory_failed = 0;
    let mut mandatory_unverified = 0;
    let mut mandatory_satisfied = 0;
    let mut optional_failed = 0;
    let mut optional_unverified = 0;
    let mut optional_satisfied = 0;

    for rule in rules {
        let rule_evidence = evidence_map
            .get(&rule.id)
            .cloned()
            .unwrap_or_default();

        let finding = evaluate_rule_with_policy(
            rule,
            &rule_evidence,
            profile,
            evaluation_date,
            evaluated_at,
            policy,
        );

        if rule.is_mandatory {
            match finding.outcome {
                RequirementOutcome::NotSatisfied => mandatory_failed += 1,
                RequirementOutcome::Unknown | RequirementOutcome::NeedsManualReview => {
                    mandatory_unverified += 1
                }
                RequirementOutcome::Satisfied => mandatory_satisfied += 1,
            }
        } else {
            match finding.outcome {
                RequirementOutcome::NotSatisfied => optional_failed += 1,
                RequirementOutcome::Unknown | RequirementOutcome::NeedsManualReview => {
                    optional_unverified += 1
                }
                RequirementOutcome::Satisfied => optional_satisfied += 1,
            }
        }

        findings.push(finding);
    }

    let total_mandatory = mandatory_failed + mandatory_unverified + mandatory_satisfied;

    let (status, summary_reason) = if mandatory_failed > 0 {
        (
            AssessmentStatus::Ineligible,
            format!(
                "Ineligible: {mandatory_failed} mandatory requirement(s) not satisfied by competitor profile."
            ),
        )
    } else if mandatory_unverified > 0 {
        (
            AssessmentStatus::NeedsVerification,
            format!(
                "Needs Verification: {mandatory_unverified} mandatory requirement(s) require verification (missing profile attributes, stale/unverified evidence, or manual review needed)."
            ),
        )
    } else if total_mandatory > 0 && mandatory_satisfied == total_mandatory {
        // All mandatory rules satisfied
        let note = if optional_failed > 0 && optional_unverified > 0 {
            format!(" (Note: {optional_failed} optional preference(s) not met, {optional_unverified} unverified)")
        } else if optional_failed > 0 {
            format!(" (Note: {optional_failed} optional preference(s) not met)")
        } else if optional_unverified > 0 {
            format!(" (Note: {optional_unverified} optional preference(s) unverified)")
        } else {
            String::new()
        };

        (
            AssessmentStatus::Eligible,
            format!("Eligible: Competitor satisfies all {mandatory_satisfied} mandatory requirement(s){note}."),
        )
    } else {
        // Only optional rules exist
        if optional_satisfied > 0 && optional_failed == 0 && optional_unverified == 0 {
            (
                AssessmentStatus::Eligible,
                format!("Eligible: Competitor satisfies all {optional_satisfied} optional criteria (no mandatory restrictions)."),
            )
        } else {
            (
                AssessmentStatus::NeedsVerification,
                "Needs Verification: Opportunity specifies only optional preferences with unverified or unconfirmed criteria.".to_string(),
            )
        }
    };

    EligibilityAssessment {
        id: Uuid::new_v4(),
        user_id,
        opportunity_id,
        status,
        summary_reason,
        detailed_findings: findings,
        evaluated_at,
        profile_snapshot: serde_json::to_value(&privacy_snapshot).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::DegreeLevel;

    fn sample_profile() -> UserProfile {
        UserProfile {
            user_id: Uuid::new_v4(),
            full_name: "Ada Lovelace".to_string(),
            country_code: "US".to_string(),
            residence_region: Some("California".to_string()),
            birth_date: NaiveDate::from_ymd_opt(2000, 5, 15).unwrap(),
            is_student: true,
            academic_institution: Some("Stanford University".to_string()),
            graduation_year: Some(2026),
            degree_level: Some(DegreeLevel::Undergraduate),
            skills: vec!["Rust".to_string(), "PostgreSQL".to_string()],
            primary_technologies: vec!["Rust".to_string(), "TypeScript".to_string()],
            experience_level: ExperienceLevel::Intermediate,
            available_hours_per_week: 20,
            portfolio_url: Some("https://ada.dev".to_string()),
            github_handle: Some("adalovelace".to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    fn sample_valid_evidence(eval_time: DateTime<Utc>) -> Vec<RuleEvidenceFinding> {
        vec![RuleEvidenceFinding {
            evidence_id: Uuid::new_v4(),
            source_id: Uuid::new_v4(),
            source_url: Some("https://example.com/rules".to_string()),
            source_title: Some("Official Participation Guide".to_string()),
            source_verification_status: Some("verified".to_string()),
            verbatim_text: "Official rulebook verbatim citation".to_string(),
            section_reference: Some("Section 2.1".to_string()),
            confidence_level: "high".to_string(),
            verified_at: eval_time - chrono::Duration::days(10), // Fresh (10 days old)
        }]
    }

    fn sample_stale_evidence(eval_time: DateTime<Utc>) -> Vec<RuleEvidenceFinding> {
        vec![RuleEvidenceFinding {
            evidence_id: Uuid::new_v4(),
            source_id: Uuid::new_v4(),
            source_url: Some("https://example.com/rules".to_string()),
            source_title: Some("Outdated Rules".to_string()),
            source_verification_status: Some("verified".to_string()),
            verbatim_text: "Stale citation".to_string(),
            section_reference: Some("Section 1".to_string()),
            confidence_level: "high".to_string(),
            verified_at: eval_time - chrono::Duration::days(250), // Stale (> 180 days)
        }]
    }

    fn sample_low_confidence_evidence(eval_time: DateTime<Utc>) -> Vec<RuleEvidenceFinding> {
        vec![RuleEvidenceFinding {
            evidence_id: Uuid::new_v4(),
            source_id: Uuid::new_v4(),
            source_url: Some("https://example.com/rumors".to_string()),
            source_title: Some("Unconfirmed Blog".to_string()),
            source_verification_status: Some("unconfirmed".to_string()),
            verbatim_text: "Unverified hearsay".to_string(),
            section_reference: None,
            confidence_level: "low".to_string(),
            verified_at: eval_time - chrono::Duration::days(5),
        }]
    }

    #[test]
    fn test_calculate_age_exact_and_leap_year() {
        let birth = NaiveDate::from_ymd_opt(2000, 2, 29).unwrap(); // Leap year birthday

        // Day before 24th birthday
        assert_eq!(calculate_age(birth, NaiveDate::from_ymd_opt(2024, 2, 28).unwrap()), 23);
        // On 24th birthday (leap year 2024)
        assert_eq!(calculate_age(birth, NaiveDate::from_ymd_opt(2024, 2, 29).unwrap()), 24);
        // Non-leap year after Feb 28
        assert_eq!(calculate_age(birth, NaiveDate::from_ymd_opt(2023, 3, 1).unwrap()), 23);
        assert_eq!(calculate_age(birth, NaiveDate::from_ymd_opt(2023, 2, 28).unwrap()), 22);
    }

    #[test]
    fn test_country_rule_with_fresh_evidence() {
        let profile = sample_profile();
        let eval_time = Utc::now();
        let eval_date = eval_time.date_naive();
        let fresh_ev = sample_valid_evidence(eval_time);

        let rule_allowed = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::CountryRestriction,
            rule_operator: RuleOperator::InSet,
            expected_value: serde_json::json!({ "countries": ["US", "CA", "GB"] }),
            is_mandatory: true,
            description: "Participants must be from US, CA, or GB".to_string(),
            created_at: eval_time,
        };

        // When fresh evidence is present -> SATISFIED
        let finding = evaluate_rule(&rule_allowed, &fresh_ev, &profile, eval_date);
        assert_eq!(finding.outcome, RequirementOutcome::Satisfied);
        assert_eq!(finding.evidence_status, EvidenceEvaluationStatus::VerifiedFresh);

        // When forbidden country -> NOT_SATISFIED
        let rule_forbidden = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::CountryRestriction,
            rule_operator: RuleOperator::NotInSet,
            expected_value: serde_json::json!({ "prohibited_countries": ["US"] }),
            is_mandatory: true,
            description: "Sanctioned countries excluded".to_string(),
            created_at: eval_time,
        };
        let finding_forbidden = evaluate_rule(&rule_forbidden, &fresh_ev, &profile, eval_date);
        assert_eq!(finding_forbidden.outcome, RequirementOutcome::NotSatisfied);

        // When missing country -> UNKNOWN
        let mut empty_country_profile = profile.clone();
        empty_country_profile.country_code = "".to_string();
        let finding_empty = evaluate_rule(&rule_allowed, &fresh_ev, &empty_country_profile, eval_date);
        assert_eq!(finding_empty.outcome, RequirementOutcome::Unknown);
        assert!(finding_empty.missing_fields.contains(&"country_code".to_string()));
    }

    #[test]
    fn test_mandatory_missing_or_stale_evidence_downgrades_to_manual_review() {
        let profile = sample_profile();
        let eval_time = Utc::now();
        let eval_date = eval_time.date_naive();

        let rule = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::AgeLimit,
            rule_operator: RuleOperator::Gte,
            expected_value: serde_json::json!({ "min_age": 18 }),
            is_mandatory: true,
            description: "Must be 18+".to_string(),
            created_at: eval_time,
        };

        // Case 1: Profile meets rule criteria (age 26 >= 18), but NO evidence exists
        let finding_no_ev = evaluate_rule(&rule, &[], &profile, eval_date);
        assert_eq!(
            finding_no_ev.outcome,
            RequirementOutcome::NeedsManualReview,
            "Mandatory rule with zero evidence must downgrade to NeedsManualReview"
        );
        assert_eq!(finding_no_ev.evidence_status, EvidenceEvaluationStatus::MissingEvidence);

        // Case 2: Evidence is stale (>180 days old)
        let stale_ev = sample_stale_evidence(eval_time);
        let finding_stale = evaluate_rule(&rule, &stale_ev, &profile, eval_date);
        assert_eq!(
            finding_stale.outcome,
            RequirementOutcome::NeedsManualReview,
            "Mandatory rule with stale evidence must downgrade to NeedsManualReview"
        );
        assert_eq!(finding_stale.evidence_status, EvidenceEvaluationStatus::StaleEvidence);

        // Case 3: Evidence is low confidence
        let low_ev = sample_low_confidence_evidence(eval_time);
        let finding_low = evaluate_rule(&rule, &low_ev, &profile, eval_date);
        assert_eq!(
            finding_low.outcome,
            RequirementOutcome::NeedsManualReview,
            "Mandatory rule with low confidence evidence must downgrade to NeedsManualReview"
        );
        assert_eq!(finding_low.evidence_status, EvidenceEvaluationStatus::LowConfidence);

        // Case 4: Evidence with rejected source
        let mut rejected_ev = sample_valid_evidence(eval_time);
        rejected_ev[0].source_verification_status = Some("rejected".to_string());
        let finding_rejected = evaluate_rule(&rule, &rejected_ev, &profile, eval_date);
        assert_eq!(finding_rejected.outcome, RequirementOutcome::NeedsManualReview);
        assert_eq!(finding_rejected.evidence_status, EvidenceEvaluationStatus::InvalidSource);
    }

    #[test]
    fn test_optional_failed_or_unverified_does_not_disqualify() {
        let profile = sample_profile(); // Student: true, Age: 26
        let opp_id = Uuid::new_v4();
        let now = Utc::now();

        let mandatory_rule = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: opp_id,
            rule_category: RuleCategory::StudentStatus,
            rule_operator: RuleOperator::BooleanFlag,
            expected_value: serde_json::json!({ "required": true }),
            is_mandatory: true,
            description: "Must be a student".to_string(),
            created_at: now,
        };

        let optional_rule = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: opp_id,
            rule_category: RuleCategory::AgeLimit,
            rule_operator: RuleOperator::Lte,
            expected_value: serde_json::json!({ "max_age": 22 }),
            is_mandatory: false, // OPTIONAL preference
            description: "Preferred youth track under 22".to_string(),
            created_at: now,
        };

        let mut evidence_map = HashMap::new();
        evidence_map.insert(mandatory_rule.id, sample_valid_evidence(now));
        evidence_map.insert(optional_rule.id, sample_valid_evidence(now));

        let assessment = evaluate_assessment(
            profile.user_id,
            opp_id,
            &[mandatory_rule, optional_rule],
            &evidence_map,
            &profile,
            now,
        );

        // Required invariant: Optional failed requirement must NOT produce INELIGIBLE
        assert_eq!(
            assessment.status,
            AssessmentStatus::Eligible,
            "Optional failed rule must not disqualify user when all mandatory rules are satisfied"
        );
        assert!(assessment.summary_reason.contains("optional preference(s) not met"));
    }

    #[test]
    fn test_privacy_profile_snapshot_excludes_pii() {
        let profile = sample_profile();
        let eval_date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        let snapshot = PrivacyProfileSnapshot::from_profile(&profile, eval_date);

        let json = serde_json::to_value(&snapshot).unwrap();

        // Must NOT contain full name
        assert!(json.get("full_name").is_none());
        // Must NOT contain exact birth date string
        assert!(json.get("birth_date").is_none());
        // Must NOT contain portfolio URL or github handle
        assert!(json.get("portfolio_url").is_none());
        assert!(json.get("github_handle").is_none());
        // MUST contain derived age
        assert_eq!(json.get("derived_age_years").and_then(|v| v.as_u64()), Some(26));
        // MUST contain country code
        assert_eq!(json.get("country_code").and_then(|v| v.as_str()), Some("US"));
    }

    #[test]
    fn test_aggregation_precedence_invariants() {
        let profile = sample_profile();
        let user_id = profile.user_id;
        let opp_id = Uuid::new_v4();
        let now = Utc::now();

        // 1. Zero rules -> NEEDS_VERIFICATION (never ELIGIBLE without rules)
        let empty_res = evaluate_assessment(user_id, opp_id, &[], &HashMap::new(), &profile, now);
        assert_eq!(empty_res.status, AssessmentStatus::NeedsVerification);

        // 2. All mandatory satisfied with fresh evidence -> ELIGIBLE
        let rule_sat1 = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: opp_id,
            rule_category: RuleCategory::CountryRestriction,
            rule_operator: RuleOperator::InSet,
            expected_value: serde_json::json!({ "countries": ["US"] }),
            is_mandatory: true,
            description: "US only".to_string(),
            created_at: now,
        };
        let rule_sat2 = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: opp_id,
            rule_category: RuleCategory::AgeLimit,
            rule_operator: RuleOperator::Gte,
            expected_value: serde_json::json!({ "min_age": 18 }),
            is_mandatory: true,
            description: "18+".to_string(),
            created_at: now,
        };

        let mut valid_map = HashMap::new();
        valid_map.insert(rule_sat1.id, sample_valid_evidence(now));
        valid_map.insert(rule_sat2.id, sample_valid_evidence(now));

        let eligible_res = evaluate_assessment(
            user_id,
            opp_id,
            &[rule_sat1.clone(), rule_sat2.clone()],
            &valid_map,
            &profile,
            now,
        );
        assert_eq!(eligible_res.status, AssessmentStatus::Eligible);

        // 3. One mandatory NOT_SATISFIED dominates even with SATISFIED and UNKNOWN
        let rule_not_sat = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: opp_id,
            rule_category: RuleCategory::AgeLimit,
            rule_operator: RuleOperator::Lte,
            expected_value: serde_json::json!({ "max_age": 20 }),
            is_mandatory: true,
            description: "Max 20".to_string(),
            created_at: now,
        };
        let rule_unknown = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: opp_id,
            rule_category: RuleCategory::TeamSize,
            rule_operator: RuleOperator::Between,
            expected_value: serde_json::json!({ "min": 2, "max": 4 }),
            is_mandatory: true,
            description: "Teams 2-4".to_string(),
            created_at: now,
        };

        valid_map.insert(rule_not_sat.id, sample_valid_evidence(now));
        valid_map.insert(rule_unknown.id, sample_valid_evidence(now));

        let mixed_ineligible = evaluate_assessment(
            user_id,
            opp_id,
            &[rule_sat1.clone(), rule_not_sat.clone(), rule_unknown.clone()],
            &valid_map,
            &profile,
            now,
        );
        assert_eq!(mixed_ineligible.status, AssessmentStatus::Ineligible);

        // 4. Mandatory SATISFIED + Mandatory UNKNOWN -> NEEDS_VERIFICATION
        let verif_res = evaluate_assessment(
            user_id,
            opp_id,
            &[rule_sat1.clone(), rule_unknown.clone()],
            &valid_map,
            &profile,
            now,
        );
        assert_eq!(verif_res.status, AssessmentStatus::NeedsVerification);

        // 5. Mandatory SATISFIED + Mandatory MANUAL_REVIEW -> NEEDS_VERIFICATION
        let rule_manual = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: opp_id,
            rule_category: RuleCategory::Custom,
            rule_operator: RuleOperator::BooleanFlag,
            expected_value: serde_json::json!({}),
            is_mandatory: true,
            description: "IP Agreement".to_string(),
            created_at: now,
        };
        valid_map.insert(rule_manual.id, sample_valid_evidence(now));

        let manual_res = evaluate_assessment(
            user_id,
            opp_id,
            &[rule_sat1.clone(), rule_manual.clone()],
            &valid_map,
            &profile,
            now,
        );
        assert_eq!(manual_res.status, AssessmentStatus::NeedsVerification);

        // 6. Mandatory SATISFIED but missing evidence -> NEEDS_VERIFICATION
        let empty_map = HashMap::new();
        let missing_ev_res = evaluate_assessment(
            user_id,
            opp_id,
            &[rule_sat1.clone(), rule_sat2.clone()],
            &empty_map, // NO EVIDENCE attached!
            &profile,
            now,
        );
        assert_eq!(
            missing_ev_res.status,
            AssessmentStatus::NeedsVerification,
            "Mandatory rules without evidence must produce NEEDS_VERIFICATION, never ELIGIBLE"
        );
    }

    // ---------------------------------------------------------------------------
    // EvidencePolicy::evaluate_evidence_set — exhaustive badge status coverage
    //
    // These tests directly validate the backend logic surfaced by the new
    // evidence-status-badge UI feature (Kiro spec: evidence-status-badge).
    // Each test asserts the EvidenceEvaluationStatus that the frontend badge
    // must display for the corresponding data condition.
    // ---------------------------------------------------------------------------

    #[test]
    fn test_evidence_status_verified_fresh() {
        let now = Utc::now();
        let policy = EvidencePolicy::default();
        let evidence = sample_valid_evidence(now); // 10 days old, high confidence, verified source
        let (status, reason) = policy.evaluate_evidence_set(&evidence, now);
        assert_eq!(
            status,
            EvidenceEvaluationStatus::VerifiedFresh,
            "Fresh, high-confidence evidence from a verified source must be VERIFIED_FRESH"
        );
        assert!(reason.is_none(), "No issue reason expected for VERIFIED_FRESH");
    }

    #[test]
    fn test_evidence_status_missing_evidence() {
        let now = Utc::now();
        let policy = EvidencePolicy::default();
        let (status, reason) = policy.evaluate_evidence_set(&[], now);
        assert_eq!(
            status,
            EvidenceEvaluationStatus::MissingEvidence,
            "Empty evidence slice must produce MISSING_EVIDENCE"
        );
        assert!(reason.is_some(), "An issue reason must accompany MISSING_EVIDENCE");
    }

    #[test]
    fn test_evidence_status_stale_evidence() {
        let now = Utc::now();
        let policy = EvidencePolicy::default();
        let evidence = sample_stale_evidence(now); // 250 days old → exceeds 180-day limit
        let (status, reason) = policy.evaluate_evidence_set(&evidence, now);
        assert_eq!(
            status,
            EvidenceEvaluationStatus::StaleEvidence,
            "Evidence older than 180 days must produce STALE_EVIDENCE"
        );
        assert!(
            reason.as_deref().unwrap_or("").contains("stale"),
            "Stale evidence reason must mention 'stale'"
        );
    }

    #[test]
    fn test_evidence_status_low_confidence() {
        let now = Utc::now();
        let policy = EvidencePolicy::default();
        let evidence = sample_low_confidence_evidence(now); // confidence_level = "low"
        let (status, reason) = policy.evaluate_evidence_set(&evidence, now);
        assert_eq!(
            status,
            EvidenceEvaluationStatus::LowConfidence,
            "Evidence with confidence_level 'low' must produce LOW_CONFIDENCE"
        );
        assert!(reason.is_some());
    }

    #[test]
    fn test_evidence_status_invalid_source_rejected() {
        let now = Utc::now();
        let policy = EvidencePolicy::default();
        let mut ev = sample_valid_evidence(now);
        ev[0].source_verification_status = Some("rejected".to_string());
        let (status, _) = policy.evaluate_evidence_set(&ev, now);
        assert_eq!(
            status,
            EvidenceEvaluationStatus::InvalidSource,
            "Evidence with rejected source verification status must produce INVALID_SOURCE"
        );
    }

    #[test]
    fn test_evidence_status_invalid_source_missing_url() {
        let now = Utc::now();
        let policy = EvidencePolicy::default(); // require_valid_source_url = true
        let mut ev = sample_valid_evidence(now);
        ev[0].source_url = None; // Remove source URL
        let (status, _) = policy.evaluate_evidence_set(&ev, now);
        assert_eq!(
            status,
            EvidenceEvaluationStatus::InvalidSource,
            "Evidence without a canonical source URL must produce INVALID_SOURCE"
        );
    }

    #[test]
    fn test_evidence_status_one_valid_among_mixed() {
        // If at least one evidence item passes the policy audit, the set is VERIFIED_FRESH.
        let now = Utc::now();
        let policy = EvidencePolicy::default();
        let mut mixed = sample_stale_evidence(now); // stale item first
        mixed.extend(sample_valid_evidence(now));  // valid item second
        let (status, reason) = policy.evaluate_evidence_set(&mixed, now);
        assert_eq!(
            status,
            EvidenceEvaluationStatus::VerifiedFresh,
            "At least one valid item in a mixed set must produce VERIFIED_FRESH"
        );
        assert!(reason.is_none());
    }

    #[test]
    fn test_evidence_status_policy_max_age_boundary() {
        let now = Utc::now();
        let policy = EvidencePolicy { max_evidence_age_days: 180, ..Default::default() };

        // Exactly at boundary: 180 days → should still be VERIFIED_FRESH
        let mut ev_at_boundary = sample_valid_evidence(now);
        ev_at_boundary[0].verified_at = now - chrono::Duration::days(180);
        let (status_boundary, _) = policy.evaluate_evidence_set(&ev_at_boundary, now);
        assert_eq!(
            status_boundary,
            EvidenceEvaluationStatus::VerifiedFresh,
            "Evidence exactly at the 180-day boundary must still be VERIFIED_FRESH"
        );

        // One day over boundary: 181 days → STALE_EVIDENCE
        let mut ev_over_boundary = sample_valid_evidence(now);
        ev_over_boundary[0].verified_at = now - chrono::Duration::days(181);
        let (status_over, _) = policy.evaluate_evidence_set(&ev_over_boundary, now);
        assert_eq!(
            status_over,
            EvidenceEvaluationStatus::StaleEvidence,
            "Evidence one day over the 180-day boundary must be STALE_EVIDENCE"
        );
    }
}
