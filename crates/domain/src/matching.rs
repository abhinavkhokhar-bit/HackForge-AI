//! Pure deterministic, explainable opportunity matching engine.
//!
//! Evaluates competitor profile fit against opportunities across 5 transparent factors:
//! 1. Skills Overlap (Weight: 30)
//! 2. Technology Overlap (Weight: 25)
//! 3. Experience-Level Fit (Weight: 15)
//! 4. Available-Time Fit (Weight: 15)
//! 5. Opportunity Preference & Context Fit (Weight: 15)
//!
//! Total weight: 100.
//! Independent of HTTP, PostgreSQL, and external AI models.
//!
//! Critical invariants:
//! - Eligibility determines whether the user CAN participate;
//!   matching determines how well the opportunity FITS the user.
//! - Matching never overrides or modifies eligibility.
//! - Unknown data is never silently treated as known zero or perfect match.
//! - Hardcoded category baselines and unproven estimates are strictly prohibited.
//! - Factors contribute to coverage ONLY when defensible data exists on both sides.

use crate::eligibility::{AssessmentStatus, EligibilityRule, RuleCategory};
use crate::opportunity::Opportunity;
use crate::profile::{ExperienceLevel, UserProfile};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

pub const MATCHING_ALGORITHM_VERSION: &str = "1.1.0";

/// Explicit data availability status for an individual scoring dimension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FactorDataStatus {
    /// Defensible data exists on both competitor profile and opportunity.
    Available,
    /// Competitor profile lacks the required information (e.g. empty skills or tech stack).
    UnknownProfileData,
    /// Opportunity does not specify requirements for this dimension (e.g. no skill rules or tech stack).
    UnknownOpportunityData,
    /// Dimension is deactivated to prevent double-counting of eligibility rules or unverified counts.
    NotApplicable,
}

impl FactorDataStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Available => "AVAILABLE",
            Self::UnknownProfileData => "UNKNOWN_PROFILE_DATA",
            Self::UnknownOpportunityData => "UNKNOWN_OPPORTUNITY_DATA",
            Self::NotApplicable => "NOT_APPLICABLE",
        }
    }
}

/// Confidence rating based on factor data availability and coverage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum MatchConfidence {
    High,
    Medium,
    Low,
}

impl MatchConfidence {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::High => "HIGH",
            Self::Medium => "MEDIUM",
            Self::Low => "LOW",
        }
    }
}

/// Eligibility status context integrated with the match score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum MatchEligibilityContext {
    Eligible,
    NeedsVerification,
    Ineligible,
    NotAssessed,
}

impl MatchEligibilityContext {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Eligible => "ELIGIBLE",
            Self::NeedsVerification => "NEEDS_VERIFICATION",
            Self::Ineligible => "INELIGIBLE",
            Self::NotAssessed => "NOT_ASSESSED",
        }
    }

    pub fn from_assessment_status(status: Option<AssessmentStatus>) -> Self {
        match status {
            Some(AssessmentStatus::Eligible) => Self::Eligible,
            Some(AssessmentStatus::NeedsVerification) => Self::NeedsVerification,
            Some(AssessmentStatus::Ineligible) => Self::Ineligible,
            None => Self::NotAssessed,
        }
    }
}

fn default_factor_status() -> FactorDataStatus {
    FactorDataStatus::Available
}

/// Factor evaluation result for an individual scoring dimension.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactorScoreBreakdown {
    pub factor_id: String,
    pub factor_name: String,
    pub weight: u32,
    pub earned_points: u32,
    pub max_points: u32,
    pub is_available: bool,
    #[serde(default = "default_factor_status")]
    pub status: FactorDataStatus,
    pub explanation: String,
    pub matched_items: Vec<String>,
    pub missing_items: Vec<String>,
    pub unavailable_reason: Option<String>,
}

/// Complete explainable opportunity match assessment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpportunityMatchScore {
    pub id: Uuid,
    pub user_id: Uuid,
    pub opportunity_id: Uuid,
    pub overall_score: u32,
    pub coverage_percentage: u32,
    pub confidence: MatchConfidence,
    pub eligibility_status: MatchEligibilityContext,
    pub is_actionable: bool,
    pub action_recommendation: String,
    pub factor_breakdowns: Vec<FactorScoreBreakdown>,
    pub strongest_factors: Vec<String>,
    pub weakest_factors: Vec<String>,
    pub missing_skills: Vec<String>,
    pub missing_technologies: Vec<String>,
    pub improvement_recommendations: Vec<String>,
    pub calculated_at: DateTime<Utc>,
    pub algorithm_version: String,
}

/// Helper function to clean, lowercase, and deduplicate string tokens.
pub fn normalize_tokens(items: &[String]) -> Vec<String> {
    let mut set = HashSet::new();
    let mut normalized = Vec::new();
    for item in items {
        let trimmed = item.trim().to_lowercase();
        if !trimmed.is_empty() && set.insert(trimmed.clone()) {
            normalized.push(trimmed);
        }
    }
    normalized.sort();
    normalized
}

/// Extracts target skills defined across the opportunity's eligibility rules.
pub fn extract_target_skills(rules: &[EligibilityRule]) -> Vec<String> {
    let mut skills = Vec::new();
    for rule in rules {
        if rule.rule_category == RuleCategory::SkillTechnology {
            if let Some(arr) = rule.expected_value.get("skills").and_then(|v| v.as_array()) {
                for val in arr {
                    if let Some(s) = val.as_str() {
                        skills.push(s.to_string());
                    }
                }
            }
        }
    }
    normalize_tokens(&skills)
}

/// Computes numeric score for Factor 1: Skills Overlap (Weight: 30).
/// Distinguishes UnknownOpportunityData and UnknownProfileData from known zero overlap.
pub fn evaluate_skills_overlap(
    user_skills: &[String],
    target_skills: &[String],
) -> FactorScoreBreakdown {
    let weight = 30;
    let norm_user = normalize_tokens(user_skills);
    let norm_target = normalize_tokens(target_skills);

    if norm_target.is_empty() {
        return FactorScoreBreakdown {
            factor_id: "skills_overlap".to_string(),
            factor_name: "Skills Overlap".to_string(),
            weight,
            earned_points: 0,
            max_points: weight,
            is_available: false,
            status: FactorDataStatus::UnknownOpportunityData,
            explanation: "Opportunity rules do not specify required or preferred technical skills.".to_string(),
            matched_items: Vec::new(),
            missing_items: Vec::new(),
            unavailable_reason: Some("No target skills specified in opportunity rules.".to_string()),
        };
    }

    if norm_user.is_empty() {
        return FactorScoreBreakdown {
            factor_id: "skills_overlap".to_string(),
            factor_name: "Skills Overlap".to_string(),
            weight,
            earned_points: 0,
            max_points: weight,
            is_available: false,
            status: FactorDataStatus::UnknownProfileData,
            explanation: "Competitor profile does not list skills. Add technical skills to your profile to evaluate this dimension.".to_string(),
            matched_items: Vec::new(),
            missing_items: norm_target,
            unavailable_reason: Some("Competitor profile skills list is unpopulated.".to_string()),
        };
    }

    let user_set: HashSet<&String> = norm_user.iter().collect();
    let mut matched = Vec::new();
    let mut missing = Vec::new();

    for t in &norm_target {
        if user_set.contains(t) {
            matched.push(t.clone());
        } else {
            missing.push(t.clone());
        }
    }

    let match_ratio = matched.len() as f64 / norm_target.len() as f64;
    let earned = (weight as f64 * match_ratio).round().min(weight as f64) as u32;

    let explanation = if matched.is_empty() {
        format!(
            "No skill overlap detected. Competitor lacks all {} required skills: {}.",
            norm_target.len(),
            missing.join(", ")
        )
    } else if missing.is_empty() {
        format!(
            "Complete skill match ({} of {} matched): {}.",
            matched.len(),
            norm_target.len(),
            matched.join(", ")
        )
    } else {
        format!(
            "Partial skill match: {} of {} skills matched ({}); missing {}.",
            matched.len(),
            norm_target.len(),
            matched.join(", "),
            missing.join(", ")
        )
    };

    FactorScoreBreakdown {
        factor_id: "skills_overlap".to_string(),
        factor_name: "Skills Overlap".to_string(),
        weight,
        earned_points: earned,
        max_points: weight,
        is_available: true,
        status: FactorDataStatus::Available,
        explanation,
        matched_items: matched,
        missing_items: missing,
        unavailable_reason: None,
    }
}

/// Computes numeric score for Factor 2: Technology Overlap (Weight: 25).
/// Distinguishes UnknownOpportunityData and UnknownProfileData from known zero overlap.
pub fn evaluate_technology_overlap(
    user_technologies: &[String],
    opportunity_technologies: &[String],
) -> FactorScoreBreakdown {
    let weight = 25;
    let norm_user = normalize_tokens(user_technologies);
    let norm_opp = normalize_tokens(opportunity_technologies);

    if norm_opp.is_empty() {
        return FactorScoreBreakdown {
            factor_id: "technology_overlap".to_string(),
            factor_name: "Technology Overlap".to_string(),
            weight,
            earned_points: 0,
            max_points: weight,
            is_available: false,
            status: FactorDataStatus::UnknownOpportunityData,
            explanation: "Opportunity does not specify target technologies or tools.".to_string(),
            matched_items: Vec::new(),
            missing_items: Vec::new(),
            unavailable_reason: Some("No target technologies specified on opportunity.".to_string()),
        };
    }

    if norm_user.is_empty() {
        return FactorScoreBreakdown {
            factor_id: "technology_overlap".to_string(),
            factor_name: "Technology Overlap".to_string(),
            weight,
            earned_points: 0,
            max_points: weight,
            is_available: false,
            status: FactorDataStatus::UnknownProfileData,
            explanation: "Competitor profile has no primary technologies listed. Add your core languages and frameworks to evaluate this dimension.".to_string(),
            matched_items: Vec::new(),
            missing_items: norm_opp,
            unavailable_reason: Some("Competitor profile primary technologies list is unpopulated.".to_string()),
        };
    }

    let user_set: HashSet<&String> = norm_user.iter().collect();
    let mut matched = Vec::new();
    let mut missing = Vec::new();

    for t in &norm_opp {
        if user_set.contains(t) {
            matched.push(t.clone());
        } else {
            missing.push(t.clone());
        }
    }

    let match_ratio = matched.len() as f64 / norm_opp.len() as f64;
    let earned = (weight as f64 * match_ratio).round().min(weight as f64) as u32;

    let explanation = if matched.is_empty() {
        format!(
            "No technology overlap. Competitor's primary stack shares none of the {} target technologies: {}.",
            norm_opp.len(),
            missing.join(", ")
        )
    } else if missing.is_empty() {
        format!(
            "Comprehensive stack alignment: all {} technologies matched ({}).",
            norm_opp.len(),
            matched.join(", ")
        )
    } else {
        format!(
            "Stack overlap of {}/{}: matched {}; opportunity also utilizes {}.",
            matched.len(),
            norm_opp.len(),
            matched.join(", "),
            missing.join(", ")
        )
    };

    FactorScoreBreakdown {
        factor_id: "technology_overlap".to_string(),
        factor_name: "Technology Overlap".to_string(),
        weight,
        earned_points: earned,
        max_points: weight,
        is_available: true,
        status: FactorDataStatus::Available,
        explanation,
        matched_items: matched,
        missing_items: missing,
        unavailable_reason: None,
    }
}

/// Computes numeric score for Factor 3: Experience-Level Fit (Weight: 15).
/// Hardcoded category-based defaults are STRICTLY prohibited. Evaluated ONLY when
/// an explicit rule in `eligibility_rules` specifies required experience level.
pub fn evaluate_experience_level_fit(
    user_level: ExperienceLevel,
    rules: &[EligibilityRule],
) -> FactorScoreBreakdown {
    let weight = 15;

    // Check if an explicit rule exists in eligibility_rules
    let rule_opt = rules
        .iter()
        .find(|r| r.rule_category == RuleCategory::ExperienceLevel);

    let (target_level_name, min_numeric_level) = match rule_opt {
        Some(rule) => {
            let min_lvl_str = rule
                .expected_value
                .get("min_level")
                .or_else(|| rule.expected_value.get("level"))
                .and_then(|v| v.as_str())
                .unwrap_or("intermediate");
            let num = match min_lvl_str.to_lowercase().as_str() {
                "beginner" => 1,
                "intermediate" => 2,
                "advanced" => 3,
                "expert" => 4,
                _ => 2,
            };
            (min_lvl_str.to_string(), num)
        }
        None => {
            // No explicit rule exists: mark dimension unavailable rather than inventing a requirement
            return FactorScoreBreakdown {
                factor_id: "experience_level_fit".to_string(),
                factor_name: "Experience-Level Fit".to_string(),
                weight,
                earned_points: 0,
                max_points: weight,
                is_available: false,
                status: FactorDataStatus::UnknownOpportunityData,
                explanation: "Opportunity does not specify an explicit experience level requirement (unverified category baselines are prohibited).".to_string(),
                matched_items: vec![format!("user_level: {:?}", user_level)],
                missing_items: Vec::new(),
                unavailable_reason: Some("No explicit experience level rule specified by opportunity organizer.".to_string()),
            };
        }
    };

    let user_numeric = match user_level {
        ExperienceLevel::Beginner => 1,
        ExperienceLevel::Intermediate => 2,
        ExperienceLevel::Advanced => 3,
        ExperienceLevel::Expert => 4,
    };

    let (earned, explanation) = if user_numeric == min_numeric_level {
        (
            15,
            format!(
                "Ideal experience fit: Competitor is {:?}, matching organizer target level ({}).",
                user_level, target_level_name
            ),
        )
    } else if user_numeric > min_numeric_level {
        (
            13,
            format!(
                "Strong qualification: Competitor level {:?} comfortably meets and exceeds organizer target level ({}).",
                user_level, target_level_name
            ),
        )
    } else {
        let diff = min_numeric_level - user_numeric;
        if diff == 1 {
            (
                8,
                format!(
                    "Moderate experience gap: Competitor is {:?}, while organizer target level is {}.",
                    user_level, target_level_name
                ),
            )
        } else if diff == 2 {
            (
                3,
                format!(
                    "Substantial experience gap: Competitor is {:?}, while organizer target level is {}.",
                    user_level, target_level_name
                ),
            )
        } else {
            (
                0,
                format!(
                    "Severe experience deficit: Competitor is {:?}, while organizer target level is {}.",
                    user_level, target_level_name
                ),
            )
        }
    };

    FactorScoreBreakdown {
        factor_id: "experience_level_fit".to_string(),
        factor_name: "Experience-Level Fit".to_string(),
        weight,
        earned_points: earned,
        max_points: weight,
        is_available: true,
        status: FactorDataStatus::Available,
        explanation,
        matched_items: vec![format!("user_level: {:?}", user_level)],
        missing_items: if user_numeric < min_numeric_level {
            vec![format!("target_level: {}", target_level_name)]
        } else {
            Vec::new()
        },
        unavailable_reason: None,
    }
}

/// Computes numeric score for Factor 4: Available-Time Fit (Weight: 15).
/// Hardcoded duration-based weekly hour estimates are STRICTLY prohibited.
/// Evaluated ONLY when an explicit rule specifies required weekly hours.
pub fn evaluate_available_time_fit(
    available_hours_per_week: i32,
    rules: &[EligibilityRule],
) -> FactorScoreBreakdown {
    let weight = 15;

    // Look for explicit time requirement in rules
    let required_hours = rules.iter().find_map(|r| {
        r.expected_value
            .get("required_hours_per_week")
            .or_else(|| r.expected_value.get("hours_per_week"))
            .and_then(|v| v.as_i64())
            .map(|h| h as i32)
    });

    let required = match required_hours {
        Some(h) if h > 0 => h,
        _ => {
            // No explicit weekly time requirement specified: mark unavailable
            return FactorScoreBreakdown {
                factor_id: "available_time_fit".to_string(),
                factor_name: "Available-Time Fit".to_string(),
                weight,
                earned_points: 0,
                max_points: weight,
                is_available: false,
                status: FactorDataStatus::UnknownOpportunityData,
                explanation: "Opportunity does not specify an explicit weekly hour commitment requirement (unproven duration estimates are prohibited).".to_string(),
                matched_items: if available_hours_per_week > 0 {
                    vec![format!("available: {}h/week", available_hours_per_week)]
                } else {
                    Vec::new()
                },
                missing_items: Vec::new(),
                unavailable_reason: Some("No explicit weekly time commitment specified by opportunity organizer.".to_string()),
            };
        }
    };

    if available_hours_per_week <= 0 {
        return FactorScoreBreakdown {
            factor_id: "available_time_fit".to_string(),
            factor_name: "Available-Time Fit".to_string(),
            weight,
            earned_points: 0,
            max_points: weight,
            is_available: false,
            status: FactorDataStatus::UnknownProfileData,
            explanation: "Competitor profile reports 0 available hours per week. Update profile availability to evaluate this dimension.".to_string(),
            matched_items: Vec::new(),
            missing_items: vec![format!("required: {}h/week", required)],
            unavailable_reason: Some("Competitor profile reports 0 available hours per week.".to_string()),
        };
    }

    let ratio = available_hours_per_week as f64 / required as f64;

    let (earned, explanation) = if ratio >= 1.0 {
        (
            15,
            format!(
                "Full time availability: Competitor has {}h/week available, meeting or exceeding verified requirement of {}h/week.",
                available_hours_per_week, required
            ),
        )
    } else if ratio >= 0.75 {
        (
            10,
            format!(
                "Manageable time commitment: Competitor has {}h/week available, slightly below verified requirement of {}h/week.",
                available_hours_per_week, required
            ),
        )
    } else if ratio >= 0.5 {
        (
            5,
            format!(
                "Significant time constraint: Competitor has {}h/week available vs verified {}h/week required.",
                available_hours_per_week, required
            ),
        )
    } else {
        (
            0,
            format!(
                "Severe time deficit: Competitor has only {}h/week available for verified {}h/week requirement.",
                available_hours_per_week, required
            ),
        )
    };

    FactorScoreBreakdown {
        factor_id: "available_time_fit".to_string(),
        factor_name: "Available-Time Fit".to_string(),
        weight,
        earned_points: earned,
        max_points: weight,
        is_available: true,
        status: FactorDataStatus::Available,
        explanation,
        matched_items: vec![format!("available: {}h/week", available_hours_per_week)],
        missing_items: if ratio < 1.0 {
            vec![format!("deficit: {}h/week", required - available_hours_per_week)]
        } else {
            Vec::new()
        },
        unavailable_reason: None,
    }
}

/// Evaluates Factor 5: Opportunity Preference & Context Fit (Weight: 15).
/// Double-counting eligibility conditions (country, format, student status) and
/// awarding points for mere URL presence are strictly removed.
/// Dimension is marked NotApplicable until defensible candidate preference models exist.
pub fn evaluate_context_fit(
    _profile: &UserProfile,
    _opportunity: &Opportunity,
) -> FactorScoreBreakdown {
    let weight = 15;
    FactorScoreBreakdown {
        factor_id: "context_fit".to_string(),
        factor_name: "Opportunity Preference & Context Fit".to_string(),
        weight,
        earned_points: 0,
        max_points: weight,
        is_available: false,
        status: FactorDataStatus::NotApplicable,
        explanation: "Dimension is currently deactivated to eliminate double-counting of eligibility rules (country restrictions, format attendance, student status) and unverified URL counts.".to_string(),
        matched_items: Vec::new(),
        missing_items: Vec::new(),
        unavailable_reason: Some("Deactivated to prevent eligibility double-counting and unverified profile link inflation.".to_string()),
    }
}

/// Evaluates comprehensive, explainable opportunity match score.
///
/// Mathematical Normalization:
/// When a subset of factors has defensible data (`status == Available`),
/// the overall score is normalized across available factor weights:
///
/// `overall_score = round((points_earned / covered_weight) * 100)`
///
/// If `covered_weight == 0`, `overall_score = 0`.
/// `coverage_percentage = round((covered_weight / total_weight) * 100)`
///
/// If `coverage_percentage < 40`, `confidence = Low` and `is_actionable = false`
/// with prominent insufficient-data disclosures.
pub fn evaluate_opportunity_match(
    user_id: Uuid,
    opportunity: &Opportunity,
    rules: &[EligibilityRule],
    profile: &UserProfile,
    eligibility_status: Option<AssessmentStatus>,
    calculated_at: DateTime<Utc>,
) -> OpportunityMatchScore {
    let target_skills = extract_target_skills(rules);

    let factor_skills = evaluate_skills_overlap(&profile.skills, &target_skills);
    let factor_tech = evaluate_technology_overlap(&profile.primary_technologies, &opportunity.technologies);
    let factor_exp = evaluate_experience_level_fit(profile.experience_level, rules);
    let factor_time = evaluate_available_time_fit(profile.available_hours_per_week, rules);
    let factor_context = evaluate_context_fit(profile, opportunity);

    let breakdowns = vec![
        factor_skills,
        factor_tech,
        factor_exp,
        factor_time,
        factor_context,
    ];

    // Compute total weights and coverage (ONLY Available factors contribute to coverage)
    let mut total_weight = 0;
    let mut covered_weight = 0;
    let mut total_earned = 0;

    let mut strongest = Vec::new();
    let mut weakest = Vec::new();

    for f in &breakdowns {
        total_weight += f.weight;
        if f.status == FactorDataStatus::Available {
            covered_weight += f.weight;
            total_earned += f.earned_points;

            let ratio = f.earned_points as f64 / f.max_points as f64;
            if ratio >= 0.8 {
                strongest.push(f.factor_name.clone());
            } else if ratio <= 0.4 {
                weakest.push(f.factor_name.clone());
            }
        }
    }

    // Normalized score calculation over available dimensions
    let overall_score = if covered_weight > 0 {
        ((total_earned as f64 / covered_weight as f64) * 100.0)
            .round()
            .min(100.0) as u32
    } else {
        0
    };

    let coverage_percentage = if total_weight > 0 {
        ((covered_weight as f64 / total_weight as f64) * 100.0).round() as u32
    } else {
        0
    };

    let confidence = if coverage_percentage >= 70 {
        MatchConfidence::High
    } else if coverage_percentage >= 40 {
        MatchConfidence::Medium
    } else {
        MatchConfidence::Low
    };

    let elig_context = MatchEligibilityContext::from_assessment_status(eligibility_status);

    // Strict eligibility and data sufficiency gating
    let (is_actionable, action_recommendation) = match elig_context {
        MatchEligibilityContext::Ineligible => (
            false,
            "INELIGIBLE: Despite compatibility scores, you do not meet one or more mandatory eligibility requirements. Review the eligibility assessment before spending time applying.".to_string(),
        ),
        MatchEligibilityContext::NeedsVerification => (
            false,
            "NEEDS VERIFICATION: Eligibility requirements are currently unconfirmed or missing documentation. Verify your qualifications before committing resources.".to_string(),
        ),
        MatchEligibilityContext::NotAssessed => (
            false,
            "ELIGIBILITY NOT ASSESSED: Run an eligibility assessment first to confirm participation criteria before relying on compatibility recommendations.".to_string(),
        ),
        MatchEligibilityContext::Eligible => {
            if coverage_percentage < 40 {
                (
                    false,
                    format!(
                        "INSUFFICIENT DATA: Only {}% of scoring dimensions could be evaluated from verified requirements. This fit score is provisional and cannot be relied upon as an actionable recommendation.",
                        coverage_percentage
                    ),
                )
            } else if overall_score >= 80 {
                (
                    true,
                    "EXCELLENT FIT: Your technical stack and skills strongly align with verified opportunity requirements. Recommended for participation.".to_string(),
                )
            } else if overall_score >= 60 {
                (
                    true,
                    "STRONG FIT: Good overall alignment with a few skill or technology gaps. Recommended with focused team preparation.".to_string(),
                )
            } else if overall_score >= 40 {
                (
                    true,
                    "MODERATE FIT: Partial overlap. Consider partnering with teammates who cover the missing technical requirements.".to_string(),
                )
            } else {
                (
                    true,
                    "LOW FIT: Significant gaps in primary stack and skill alignment. Substantial self-study or complementary teammates required.".to_string(),
                )
            }
        }
    };

    // Missing skills and technologies
    let missing_skills = breakdowns[0].missing_items.clone();
    let missing_technologies = breakdowns[1].missing_items.clone();

    // Recommendations
    let mut improvement_recommendations = Vec::new();
    if !missing_skills.is_empty() {
        improvement_recommendations.push(format!(
            "Acquire or highlight proficiency in missing skills: {}.",
            missing_skills.join(", ")
        ));
    }
    if !missing_technologies.is_empty() {
        improvement_recommendations.push(format!(
            "Build or document projects utilizing the core stack: {}.",
            missing_technologies.join(", ")
        ));
    }

    OpportunityMatchScore {
        id: Uuid::new_v4(),
        user_id,
        opportunity_id: opportunity.id,
        overall_score,
        coverage_percentage,
        confidence,
        eligibility_status: elig_context,
        is_actionable,
        action_recommendation,
        factor_breakdowns: breakdowns,
        strongest_factors: strongest,
        weakest_factors: weakest,
        missing_skills,
        missing_technologies,
        improvement_recommendations,
        calculated_at,
        algorithm_version: MATCHING_ALGORITHM_VERSION.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eligibility::RuleOperator;
    use crate::opportunity::{OpportunityCategory, OpportunityFormat, OpportunityStatus};
    use crate::profile::DegreeLevel;
    use chrono::{Duration, NaiveDate};

    fn make_test_user(user_id: Uuid) -> UserProfile {
        UserProfile {
            user_id,
            full_name: "Ada Lovelace".to_string(),
            country_code: "US".to_string(),
            residence_region: Some("California".to_string()),
            birth_date: NaiveDate::from_ymd_opt(1996, 12, 10).unwrap(),
            is_student: false,
            academic_institution: None,
            graduation_year: Some(2018),
            degree_level: Some(DegreeLevel::Undergraduate),
            skills: vec![
                "Rust".to_string(),
                "Distributed Systems".to_string(),
                "API Design".to_string(),
            ],
            primary_technologies: vec![
                "Rust".to_string(),
                "PostgreSQL".to_string(),
                "Docker".to_string(),
            ],
            experience_level: ExperienceLevel::Advanced,
            available_hours_per_week: 25,
            portfolio_url: Some("https://ada.dev".to_string()),
            github_handle: Some("adalovelace".to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    fn make_test_opportunity(opp_id: Uuid) -> Opportunity {
        let now = Utc::now();
        Opportunity {
            id: opp_id,
            slug: "global-hack-2026".to_string(),
            title: "Global Hack 2026".to_string(),
            organization_name: "Forge Foundation".to_string(),
            short_description: "Build robust distributed applications".to_string(),
            full_description: "Full description".to_string(),
            format: OpportunityFormat::Online,
            category: OpportunityCategory::Hackathon,
            website_url: Some("https://globalhack.dev".to_string()),
            application_url: Some("https://globalhack.dev/apply".to_string()),
            location_city: None,
            location_country_code: None,
            total_prize_pool_usd: 75000.0,
            registration_start_at: now - Duration::days(10),
            submission_deadline_at: now + Duration::days(20),
            event_start_at: now,
            event_end_at: now + Duration::days(3),
            is_featured: true,
            status: OpportunityStatus::Active,
            verified_at: Some(now),
            verified_by: Some("Curator".to_string()),
            confidence_score: 1.0,
            technologies: vec![
                "Rust".to_string(),
                "PostgreSQL".to_string(),
                "Docker".to_string(),
            ],
            timezone: "UTC".to_string(),
            published_at: Some(now),
            created_at: now,
            updated_at: now,
        }
    }

    fn make_skill_rule(opp_id: Uuid, skills: Vec<&str>) -> EligibilityRule {
        EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: opp_id,
            rule_category: RuleCategory::SkillTechnology,
            rule_operator: RuleOperator::ContainsAll,
            expected_value: serde_json::json!({ "skills": skills }),
            is_mandatory: true,
            description: "Target skills".to_string(),
            created_at: Utc::now(),
        }
    }

    // 1. Empty but explicitly known skill list
    #[test]
    fn test_empty_but_known_skill_list() {
        let user_skills = vec!["python".to_string()];
        let target_skills = vec!["rust".to_string()];
        let res = evaluate_skills_overlap(&user_skills, &target_skills);

        assert_eq!(res.status, FactorDataStatus::Available);
        assert_eq!(res.earned_points, 0);
        assert!(res.is_available);
    }

    // 2. Missing skill profile
    #[test]
    fn test_missing_skill_profile() {
        let user_skills: Vec<String> = vec![];
        let target_skills = vec!["rust".to_string()];
        let res = evaluate_skills_overlap(&user_skills, &target_skills);

        assert_eq!(res.status, FactorDataStatus::UnknownProfileData);
        assert!(!res.is_available);
        assert_eq!(res.earned_points, 0);
    }

    // 3. Missing opportunity skill requirements
    #[test]
    fn test_missing_opportunity_skill_requirements() {
        let user_skills = vec!["rust".to_string()];
        let target_skills: Vec<String> = vec![];
        let res = evaluate_skills_overlap(&user_skills, &target_skills);

        assert_eq!(res.status, FactorDataStatus::UnknownOpportunityData);
        assert!(!res.is_available);
        assert_eq!(res.earned_points, 0);
    }

    // 4. Empty but explicitly known technology list
    #[test]
    fn test_empty_but_known_technology_list() {
        let user_tech = vec!["c++".to_string()];
        let opp_tech = vec!["rust".to_string()];
        let res = evaluate_technology_overlap(&user_tech, &opp_tech);

        assert_eq!(res.status, FactorDataStatus::Available);
        assert_eq!(res.earned_points, 0);
        assert!(res.is_available);
    }

    // 5. Missing technology profile
    #[test]
    fn test_missing_technology_profile() {
        let user_tech: Vec<String> = vec![];
        let opp_tech = vec!["rust".to_string()];
        let res = evaluate_technology_overlap(&user_tech, &opp_tech);

        assert_eq!(res.status, FactorDataStatus::UnknownProfileData);
        assert!(!res.is_available);
    }

    // 6. Missing opportunity technologies
    #[test]
    fn test_missing_opportunity_technologies() {
        let user_tech = vec!["rust".to_string()];
        let opp_tech: Vec<String> = vec![];
        let res = evaluate_technology_overlap(&user_tech, &opp_tech);

        assert_eq!(res.status, FactorDataStatus::UnknownOpportunityData);
        assert!(!res.is_available);
    }

    // 7. Missing experience requirement (NO hardcoded category defaults)
    #[test]
    fn test_missing_experience_requirement() {
        let res = evaluate_experience_level_fit(ExperienceLevel::Expert, &[]);
        assert_eq!(res.status, FactorDataStatus::UnknownOpportunityData);
        assert!(!res.is_available);
        assert_eq!(res.earned_points, 0);
        assert!(res.explanation.contains("unverified category baselines are prohibited"));
    }

    // 8. Missing time requirement (NO hardcoded duration estimates)
    #[test]
    fn test_missing_time_requirement() {
        let res = evaluate_available_time_fit(25, &[]);
        assert_eq!(res.status, FactorDataStatus::UnknownOpportunityData);
        assert!(!res.is_available);
        assert_eq!(res.earned_points, 0);
        assert!(res.explanation.contains("unproven duration estimates are prohibited"));
    }

    // 9. All factors unavailable
    #[test]
    fn test_all_factors_unavailable() {
        let mut user = make_test_user(Uuid::new_v4());
        user.skills.clear();
        user.primary_technologies.clear();

        let mut opp = make_test_opportunity(Uuid::new_v4());
        opp.technologies.clear();

        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[],
            &user,
            Some(AssessmentStatus::Eligible),
            Utc::now(),
        );

        assert_eq!(score.coverage_percentage, 0);
        assert_eq!(score.confidence, MatchConfidence::Low);
        assert_eq!(score.overall_score, 0);
        assert_eq!(score.is_actionable, false);
        assert!(score.action_recommendation.contains("INSUFFICIENT DATA"));
    }

    // 10. Only one factor available
    #[test]
    fn test_only_one_factor_available() {
        let user = make_test_user(Uuid::new_v4());
        let mut opp = make_test_opportunity(Uuid::new_v4());
        // Only technology is available (weight 25)
        // User has 3 of 3 tech matched -> 25/25
        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[], // No skill, exp, time rules
            &user,
            Some(AssessmentStatus::Eligible),
            Utc::now(),
        );

        // Covered weight is 25/100 -> coverage is 25%
        assert_eq!(score.coverage_percentage, 25);
        // Normalized score is 100
        assert_eq!(score.overall_score, 100);
        // But coverage is < 40%, so confidence is Low and NOT actionable!
        assert_eq!(score.confidence, MatchConfidence::Low);
        assert_eq!(score.is_actionable, false);
        assert!(score.action_recommendation.contains("INSUFFICIENT DATA"));
    }

    // 11. Known zero overlap with complete data
    #[test]
    fn test_known_zero_overlap_with_complete_data() {
        let mut user = make_test_user(Uuid::new_v4());
        user.skills = vec!["Python".to_string()];
        user.primary_technologies = vec!["Django".to_string()];

        let opp = make_test_opportunity(Uuid::new_v4()); // Requires Rust, PostgreSQL, Docker
        let rule = make_skill_rule(opp.id, vec!["Rust", "Distributed Systems"]);

        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[rule],
            &user,
            Some(AssessmentStatus::Eligible),
            Utc::now(),
        );

        // Covered: Skills(30) + Tech(25) = 55%
        assert_eq!(score.coverage_percentage, 55);
        assert_eq!(score.confidence, MatchConfidence::Medium);
        assert_eq!(score.overall_score, 0);
        assert_eq!(score.is_actionable, true);
        assert!(score.action_recommendation.contains("LOW FIT"));
    }

    // 12. Partial coverage
    #[test]
    fn test_partial_coverage() {
        let user = make_test_user(Uuid::new_v4());
        let opp = make_test_opportunity(Uuid::new_v4());
        let rule_skills = make_skill_rule(opp.id, vec!["Rust", "Systems Architecture"]);

        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[rule_skills],
            &user,
            Some(AssessmentStatus::Eligible),
            Utc::now(),
        );

        // Skills (30) + Tech (25) = 55% coverage
        assert_eq!(score.coverage_percentage, 55);
        assert_eq!(score.confidence, MatchConfidence::Medium);
        assert!(score.is_actionable);
    }

    // 13. Deterministic repeated calculations
    #[test]
    fn test_deterministic_repeated_calculations() {
        let user = make_test_user(Uuid::new_v4());
        let opp = make_test_opportunity(Uuid::new_v4());
        let rule = make_skill_rule(opp.id, vec!["Rust", "Distributed Systems"]);
        let now = Utc::now();

        let run1 = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[rule.clone()],
            &user,
            Some(AssessmentStatus::Eligible),
            now,
        );
        let run2 = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[rule],
            &user,
            Some(AssessmentStatus::Eligible),
            now,
        );

        assert_eq!(run1.overall_score, run2.overall_score);
        assert_eq!(run1.coverage_percentage, run2.coverage_percentage);
        assert_eq!(run1.confidence, run2.confidence);
        assert_eq!(run1.factor_breakdowns, run2.factor_breakdowns);
    }

    // 14. Score bounds from 0 to 100
    #[test]
    fn test_score_bounds_from_0_to_100() {
        let user = make_test_user(Uuid::new_v4());
        let opp = make_test_opportunity(Uuid::new_v4());
        let rule = make_skill_rule(opp.id, vec!["Rust", "Distributed Systems"]);

        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[rule],
            &user,
            Some(AssessmentStatus::Eligible),
            Utc::now(),
        );

        assert!(score.overall_score <= 100);
        assert!(score.overall_score >= 0);
    }
}
