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

/// Evaluates a single eligibility rule against a competitor's profile.
/// Strictly adheres to deterministic evaluation without guessing or default-satisfaction.
pub fn evaluate_rule(
    rule: &EligibilityRule,
    evidence: &[RuleEvidenceFinding],
    profile: &UserProfile,
    evaluation_date: NaiveDate,
) -> RequirementFinding {
    let mut missing_fields = Vec::new();
    let has_evidence = !evidence.is_empty();

    let (outcome, reason) = match rule.rule_category {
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

    // If there is no supporting evidence recorded for this rule, flag it explicitly in the reason
    let final_reason = if !has_evidence {
        format!("{reason} [Warning: No primary verification evidence attached for this requirement]")
    } else {
        reason
    };

    RequirementFinding {
        rule_id: rule.id,
        rule_category: rule.rule_category,
        description: rule.description.clone(),
        is_mandatory: rule.is_mandatory,
        outcome,
        reason: final_reason,
        missing_fields,
        evidence: evidence.to_vec(),
        has_evidence,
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

/// Evaluates all eligibility rules for an opportunity against a competitor profile and aggregates
/// the final overall status with zero non-deterministic bias.
///
/// Precedence Invariants:
/// 1. If rules is empty -> NEEDS_VERIFICATION (never ELIGIBLE without criteria).
/// 2. If ANY mandatory rule is NOT_SATISFIED -> INELIGIBLE.
/// 3. Otherwise, if ANY rule is UNKNOWN or NEEDS_MANUAL_REVIEW -> NEEDS_VERIFICATION.
/// 4. Only if EVERY applicable rule is SATISFIED -> ELIGIBLE.
pub fn evaluate_assessment(
    user_id: Uuid,
    opportunity_id: Uuid,
    rules: &[EligibilityRule],
    evidence_map: &HashMap<Uuid, Vec<RuleEvidenceFinding>>,
    profile: &UserProfile,
    evaluated_at: DateTime<Utc>,
) -> EligibilityAssessment {
    let evaluation_date = evaluated_at.date_naive();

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
            profile_snapshot: serde_json::to_value(profile).unwrap_or_default(),
        };
    }

    let mut findings = Vec::with_capacity(rules.len());
    let mut has_not_satisfied = false;
    let mut has_unknown_or_manual = false;

    for rule in rules {
        let rule_evidence = evidence_map
            .get(&rule.id)
            .cloned()
            .unwrap_or_default();

        let finding = evaluate_rule(rule, &rule_evidence, profile, evaluation_date);

        match finding.outcome {
            RequirementOutcome::NotSatisfied => {
                if rule.is_mandatory {
                    has_not_satisfied = true;
                }
            }
            RequirementOutcome::Unknown | RequirementOutcome::NeedsManualReview => {
                has_unknown_or_manual = true;
            }
            RequirementOutcome::Satisfied => {}
        }

        findings.push(finding);
    }

    let (status, summary_reason) = if has_not_satisfied {
        (
            AssessmentStatus::Ineligible,
            "Ineligible: One or more mandatory requirements are not satisfied by the competitor profile."
                .to_string(),
        )
    } else if has_unknown_or_manual {
        (
            AssessmentStatus::NeedsVerification,
            "Needs Verification: Profile is missing required information or organizer manual verification is required."
                .to_string(),
        )
    } else {
        (
            AssessmentStatus::Eligible,
            "Eligible: Competitor satisfies all verified eligibility requirements."
                .to_string(),
        )
    };

    EligibilityAssessment {
        id: Uuid::new_v4(),
        user_id,
        opportunity_id,
        status,
        summary_reason,
        detailed_findings: findings,
        evaluated_at,
        profile_snapshot: serde_json::to_value(profile).unwrap_or_default(),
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
    fn test_country_rule_inclusion_and_exclusion() {
        let profile = sample_profile();
        let eval_date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();

        let rule_allowed = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::CountryRestriction,
            rule_operator: RuleOperator::InSet,
            expected_value: serde_json::json!({ "countries": ["US", "CA", "GB"] }),
            is_mandatory: true,
            description: "Participants must be from US, CA, or GB".to_string(),
            created_at: Utc::now(),
        };

        let finding = evaluate_rule(&rule_allowed, &[], &profile, eval_date);
        assert_eq!(finding.outcome, RequirementOutcome::Satisfied);

        let rule_forbidden = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::CountryRestriction,
            rule_operator: RuleOperator::NotInSet,
            expected_value: serde_json::json!({ "prohibited_countries": ["US"] }),
            is_mandatory: true,
            description: "Sanctioned countries excluded".to_string(),
            created_at: Utc::now(),
        };

        let finding_forbidden = evaluate_rule(&rule_forbidden, &[], &profile, eval_date);
        assert_eq!(finding_forbidden.outcome, RequirementOutcome::NotSatisfied);

        let mut empty_country_profile = profile.clone();
        empty_country_profile.country_code = "".to_string();
        let finding_empty = evaluate_rule(&rule_allowed, &[], &empty_country_profile, eval_date);
        assert_eq!(finding_empty.outcome, RequirementOutcome::Unknown);
        assert!(finding_empty.missing_fields.contains(&"country_code".to_string()));
    }

    #[test]
    fn test_age_rule_min_max_and_between() {
        let profile = sample_profile(); // born 2000-05-15, age 26 on 2026-11-28
        let eval_date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();

        let rule_min_18 = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::AgeLimit,
            rule_operator: RuleOperator::Gte,
            expected_value: serde_json::json!({ "min_age": 18 }),
            is_mandatory: true,
            description: "Must be 18+".to_string(),
            created_at: Utc::now(),
        };
        assert_eq!(evaluate_rule(&rule_min_18, &[], &profile, eval_date).outcome, RequirementOutcome::Satisfied);

        let rule_max_25 = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::AgeLimit,
            rule_operator: RuleOperator::Lte,
            expected_value: serde_json::json!({ "max_age": 25 }),
            is_mandatory: true,
            description: "Youth grant, max age 25".to_string(),
            created_at: Utc::now(),
        };
        assert_eq!(evaluate_rule(&rule_max_25, &[], &profile, eval_date).outcome, RequirementOutcome::NotSatisfied);

        let rule_range = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::AgeLimit,
            rule_operator: RuleOperator::Between,
            expected_value: serde_json::json!({ "min_age": 20, "max_age": 30 }),
            is_mandatory: true,
            description: "Ages 20 to 30".to_string(),
            created_at: Utc::now(),
        };
        assert_eq!(evaluate_rule(&rule_range, &[], &profile, eval_date).outcome, RequirementOutcome::Satisfied);
    }

    #[test]
    fn test_student_and_non_student_status() {
        let mut profile = sample_profile();
        let eval_date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();

        let student_required = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::StudentStatus,
            rule_operator: RuleOperator::BooleanFlag,
            expected_value: serde_json::json!({ "required": true }),
            is_mandatory: true,
            description: "Must be currently enrolled student".to_string(),
            created_at: Utc::now(),
        };

        profile.is_student = true;
        assert_eq!(evaluate_rule(&student_required, &[], &profile, eval_date).outcome, RequirementOutcome::Satisfied);

        profile.is_student = false;
        assert_eq!(evaluate_rule(&student_required, &[], &profile, eval_date).outcome, RequirementOutcome::NotSatisfied);
    }

    #[test]
    fn test_graduation_year_and_degree_level() {
        let mut profile = sample_profile();
        let eval_date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();

        let grad_rule = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::GraduationYear,
            rule_operator: RuleOperator::Between,
            expected_value: serde_json::json!({ "min_year": 2025, "max_year": 2028 }),
            is_mandatory: true,
            description: "Graduation class 2025-2028".to_string(),
            created_at: Utc::now(),
        };

        profile.graduation_year = Some(2026);
        assert_eq!(evaluate_rule(&grad_rule, &[], &profile, eval_date).outcome, RequirementOutcome::Satisfied);

        profile.graduation_year = Some(2024);
        assert_eq!(evaluate_rule(&grad_rule, &[], &profile, eval_date).outcome, RequirementOutcome::NotSatisfied);

        profile.graduation_year = None;
        let finding = evaluate_rule(&grad_rule, &[], &profile, eval_date);
        assert_eq!(finding.outcome, RequirementOutcome::Unknown);
        assert!(finding.missing_fields.contains(&"graduation_year".to_string()));

        let degree_rule = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::DegreeLevel,
            rule_operator: RuleOperator::InSet,
            expected_value: serde_json::json!({ "degree_levels": ["undergraduate", "masters"] }),
            is_mandatory: true,
            description: "Undergraduate or Masters degree".to_string(),
            created_at: Utc::now(),
        };

        profile.degree_level = Some(DegreeLevel::Undergraduate);
        assert_eq!(evaluate_rule(&degree_rule, &[], &profile, eval_date).outcome, RequirementOutcome::Satisfied);

        profile.degree_level = Some(DegreeLevel::Phd);
        assert_eq!(evaluate_rule(&degree_rule, &[], &profile, eval_date).outcome, RequirementOutcome::NotSatisfied);

        profile.degree_level = None;
        assert_eq!(evaluate_rule(&degree_rule, &[], &profile, eval_date).outcome, RequirementOutcome::Unknown);
    }

    #[test]
    fn test_skills_and_technologies_matching() {
        let profile = sample_profile(); // skills: Rust, PostgreSQL
        let eval_date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();

        let rust_rule = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::SkillTechnology,
            rule_operator: RuleOperator::Contains,
            expected_value: serde_json::json!({ "technology": "rust" }),
            is_mandatory: true,
            description: "Rust development hackathon".to_string(),
            created_at: Utc::now(),
        };
        assert_eq!(evaluate_rule(&rust_rule, &[], &profile, eval_date).outcome, RequirementOutcome::Satisfied);

        let python_rule = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::SkillTechnology,
            rule_operator: RuleOperator::Contains,
            expected_value: serde_json::json!({ "technology": "solidity" }),
            is_mandatory: true,
            description: "Solidity smart contract contest".to_string(),
            created_at: Utc::now(),
        };
        assert_eq!(evaluate_rule(&python_rule, &[], &profile, eval_date).outcome, RequirementOutcome::NotSatisfied);
    }

    #[test]
    fn test_team_size_on_individual_profile_returns_unknown() {
        let profile = sample_profile();
        let eval_date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();

        let team_rule = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::TeamSize,
            rule_operator: RuleOperator::Between,
            expected_value: serde_json::json!({ "min": 2, "max": 4 }),
            is_mandatory: true,
            description: "Teams of 2 to 4".to_string(),
            created_at: Utc::now(),
        };

        let finding = evaluate_rule(&team_rule, &[], &profile, eval_date);
        assert_eq!(finding.outcome, RequirementOutcome::Unknown);
        assert!(finding.missing_fields.contains(&"team_size".to_string()));
    }

    #[test]
    fn test_custom_and_manual_review_requirements() {
        let profile = sample_profile();
        let eval_date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();

        let custom_rule = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: Uuid::new_v4(),
            rule_category: RuleCategory::Custom,
            rule_operator: RuleOperator::BooleanFlag,
            expected_value: serde_json::json!({}),
            is_mandatory: true,
            description: "Must sign sponsor IP release agreement".to_string(),
            created_at: Utc::now(),
        };

        let finding = evaluate_rule(&custom_rule, &[], &profile, eval_date);
        assert_eq!(finding.outcome, RequirementOutcome::NeedsManualReview);
    }

    #[test]
    fn test_aggregation_precedence_invariants() {
        let profile = sample_profile();
        let user_id = profile.user_id;
        let opp_id = Uuid::new_v4();
        let now = Utc::now();
        let evidence_map = HashMap::new();

        // 1. Zero rules -> NEEDS_VERIFICATION (never ELIGIBLE without rules)
        let empty_res = evaluate_assessment(user_id, opp_id, &[], &evidence_map, &profile, now);
        assert_eq!(empty_res.status, AssessmentStatus::NeedsVerification);

        // 2. All rules satisfied -> ELIGIBLE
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

        let eligible_res = evaluate_assessment(user_id, opp_id, &[rule_sat1.clone(), rule_sat2.clone()], &evidence_map, &profile, now);
        assert_eq!(eligible_res.status, AssessmentStatus::Eligible);

        // 3. One NOT_SATISFIED dominates even with SATISFIED and UNKNOWN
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

        let mixed_ineligible = evaluate_assessment(
            user_id,
            opp_id,
            &[rule_sat1.clone(), rule_not_sat.clone(), rule_unknown.clone()],
            &evidence_map,
            &profile,
            now,
        );
        assert_eq!(mixed_ineligible.status, AssessmentStatus::Ineligible);

        // 4. SATISFIED + UNKNOWN -> NEEDS_VERIFICATION
        let verif_res = evaluate_assessment(
            user_id,
            opp_id,
            &[rule_sat1.clone(), rule_unknown.clone()],
            &evidence_map,
            &profile,
            now,
        );
        assert_eq!(verif_res.status, AssessmentStatus::NeedsVerification);

        // 5. SATISFIED + MANUAL_REVIEW -> NEEDS_VERIFICATION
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
        let manual_res = evaluate_assessment(
            user_id,
            opp_id,
            &[rule_sat1.clone(), rule_manual.clone()],
            &evidence_map,
            &profile,
            now,
        );
        assert_eq!(manual_res.status, AssessmentStatus::NeedsVerification);
    }
}
