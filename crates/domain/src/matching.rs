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
//! Critical invariant: Eligibility determines whether the user CAN participate;
//! matching determines how well the opportunity FITS the user.
//! Matching never overrides or modifies eligibility.

use crate::eligibility::{AssessmentStatus, EligibilityRule, RuleCategory};
use crate::opportunity::{Opportunity, OpportunityCategory, OpportunityFormat};
use crate::profile::{ExperienceLevel, UserProfile};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub const MATCHING_ALGORITHM_VERSION: &str = "1.0.0";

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

/// Factor evaluation result for an individual scoring dimension.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactorScoreBreakdown {
    pub factor_id: String,
    pub factor_name: String,
    pub weight: u32,
    pub earned_points: u32,
    pub max_points: u32,
    pub is_available: bool,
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
            explanation: "Opportunity rules do not specify required technical or domain skills.".to_string(),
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
            is_available: true,
            explanation: "Competitor profile specifies no skills. Add technical skills to your profile to earn match points.".to_string(),
            matched_items: Vec::new(),
            missing_items: norm_target,
            unavailable_reason: None,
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
        explanation,
        matched_items: matched,
        missing_items: missing,
        unavailable_reason: None,
    }
}

/// Computes numeric score for Factor 2: Technology Overlap (Weight: 25).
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
            is_available: true,
            explanation: "Competitor profile has no primary technologies listed. Add your core languages and frameworks to earn match points.".to_string(),
            matched_items: Vec::new(),
            missing_items: norm_opp,
            unavailable_reason: None,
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
        explanation,
        matched_items: matched,
        missing_items: missing,
        unavailable_reason: None,
    }
}

/// Computes numeric score for Factor 3: Experience-Level Fit (Weight: 15).
pub fn evaluate_experience_level_fit(
    user_level: ExperienceLevel,
    rules: &[EligibilityRule],
    category: OpportunityCategory,
) -> FactorScoreBreakdown {
    let weight = 15;

    // Check if an explicit rule exists in eligibility_rules
    let rule_opt = rules
        .iter()
        .find(|r| r.rule_category == RuleCategory::ExperienceLevel);

    let (target_level_name, min_numeric_level) = if let Some(rule) = rule_opt {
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
    } else {
        // Inferred baseline from category taxonomy
        match category {
            OpportunityCategory::Hackathon => ("intermediate (open to all)".to_string(), 2),
            OpportunityCategory::Fellowship => ("advanced".to_string(), 3),
            OpportunityCategory::Grant => ("advanced".to_string(), 3),
            OpportunityCategory::Internship => ("beginner".to_string(), 1),
            OpportunityCategory::Competition => ("intermediate".to_string(), 2),
            OpportunityCategory::DeveloperProgram => ("intermediate".to_string(), 2),
            OpportunityCategory::Other => ("intermediate".to_string(), 2),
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
                "Ideal experience fit: Competitor is {:?}, matching expected target level ({}).",
                user_level, target_level_name
            ),
        )
    } else if user_numeric > min_numeric_level {
        // Highly qualified / surplus experience
        (
            13,
            format!(
                "Strong qualification: Competitor level {:?} comfortably meets and exceeds expected target level ({}).",
                user_level, target_level_name
            ),
        )
    } else {
        // Experience deficit
        let diff = min_numeric_level - user_numeric;
        if diff == 1 {
            (
                8,
                format!(
                    "Moderate experience gap: Competitor is {:?}, while target level is {}.",
                    user_level, target_level_name
                ),
            )
        } else if diff == 2 {
            (
                3,
                format!(
                    "Substantial experience gap: Competitor is {:?}, while target level is {}.",
                    user_level, target_level_name
                ),
            )
        } else {
            (
                0,
                format!(
                    "Severe experience deficit: Competitor is {:?}, while target level is {}.",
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
pub fn evaluate_available_time_fit(
    available_hours_per_week: i32,
    event_start: DateTime<Utc>,
    event_end: DateTime<Utc>,
    category: OpportunityCategory,
) -> FactorScoreBreakdown {
    let weight = 15;

    let duration_days = (event_end - event_start).num_days().max(1);
    let required_hours_per_week = if duration_days <= 3 {
        20 // Weekend sprint
    } else if duration_days <= 14 {
        15 // 1-2 week hackathon
    } else if matches!(
        category,
        OpportunityCategory::Internship | OpportunityCategory::Fellowship
    ) {
        30 // Intensive internship / fellowship
    } else {
        10 // Extended multi-week hackathon or grant
    };

    if available_hours_per_week <= 0 {
        return FactorScoreBreakdown {
            factor_id: "available_time_fit".to_string(),
            factor_name: "Available-Time Fit".to_string(),
            weight,
            earned_points: 0,
            max_points: weight,
            is_available: true,
            explanation: "Competitor profile reports 0 available hours per week. Update profile availability to compete.".to_string(),
            matched_items: Vec::new(),
            missing_items: vec![format!("required: {}h/week", required_hours_per_week)],
            unavailable_reason: None,
        };
    }

    let ratio = available_hours_per_week as f64 / required_hours_per_week as f64;

    let (earned, explanation) = if ratio >= 1.0 {
        (
            15,
            format!(
                "Full time availability: Competitor has {}h/week available, fully covering the estimated requirement of {}h/week over {} days.",
                available_hours_per_week, required_hours_per_week, duration_days
            ),
        )
    } else if ratio >= 0.75 {
        (
            10,
            format!(
                "Manageable time commitment: Competitor has {}h/week available, slightly below estimated requirement of {}h/week.",
                available_hours_per_week, required_hours_per_week
            ),
        )
    } else if ratio >= 0.5 {
        (
            5,
            format!(
                "Significant time constraint: Competitor has {}h/week available vs estimated {}h/week required.",
                available_hours_per_week, required_hours_per_week
            ),
        )
    } else {
        (
            0,
            format!(
                "Severe time deficit: Competitor has only {}h/week available for a {}h/week requirement.",
                available_hours_per_week, required_hours_per_week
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
        explanation,
        matched_items: vec![format!("available: {}h/week", available_hours_per_week)],
        missing_items: if ratio < 1.0 {
            vec![format!(
                "deficit: {}h/week",
                required_hours_per_week - available_hours_per_week
            )]
        } else {
            Vec::new()
        },
        unavailable_reason: None,
    }
}

/// Computes numeric score for Factor 5: Opportunity Preference & Context Fit (Weight: 15).
pub fn evaluate_context_fit(
    profile: &UserProfile,
    opportunity: &Opportunity,
) -> FactorScoreBreakdown {
    let weight = 15;
    let mut earned = 0;
    let mut explanations = Vec::new();
    let mut missing = Vec::new();

    // 1. Format & Location alignment (up to 7 points)
    match opportunity.format {
        OpportunityFormat::Online => {
            earned += 7;
            explanations.push("Online format guarantees zero geographical friction (7/7).");
        }
        OpportunityFormat::InPerson => {
            if let Some(ref opp_country) = opportunity.location_country_code {
                if profile.country_code.eq_ignore_ascii_case(opp_country) {
                    if let (Some(ref u_reg), Some(ref o_city)) =
                        (&profile.residence_region, &opportunity.location_city)
                    {
                        if u_reg.eq_ignore_ascii_case(o_city) {
                            earned += 7;
                            explanations.push("In-person event in competitor's home city (7/7).");
                        } else {
                            earned += 5;
                            explanations.push("In-person event in competitor's country; regional travel required (5/7).");
                        }
                    } else {
                        earned += 5;
                        explanations.push("In-person event in same country (5/7).");
                    }
                } else {
                    earned += 2;
                    explanations.push(
                        "In-person event requires international travel across borders (2/7).",
                    );
                    missing.push("local_presence".to_string());
                }
            } else {
                earned += 5;
                explanations.push("In-person event location details unspecified (5/7).");
            }
        }
        OpportunityFormat::Hybrid => {
            if let Some(ref opp_country) = opportunity.location_country_code {
                if profile.country_code.eq_ignore_ascii_case(opp_country) {
                    earned += 7;
                    explanations.push("Hybrid event in same country; in-person or remote access available (7/7).");
                } else {
                    earned += 5;
                    explanations.push("Hybrid event; remote attendance accessible internationally (5/7).");
                }
            } else {
                earned += 6;
                explanations.push("Hybrid event supports remote participation (6/7).");
            }
        }
    }

    // 2. Student / Career context alignment (up to 4 points)
    if matches!(
        opportunity.category,
        OpportunityCategory::Internship | OpportunityCategory::Fellowship
    ) {
        if profile.is_student {
            earned += 4;
            explanations.push("Student status directly matches academic/fellowship target (4/4).");
        } else {
            earned += 1;
            explanations.push("Non-student profile applying for student/fellowship opportunity (1/4).");
            missing.push("student_enrollment".to_string());
        }
    } else {
        earned += 4;
        explanations.push("Open professional/student category welcome (4/4).");
    }

    // 3. Builder portfolio proof (up to 4 points)
    match (profile.portfolio_url.is_some(), profile.github_handle.is_some()) {
        (true, true) => {
            earned += 4;
            explanations.push("Both portfolio and GitHub profile provided, demonstrating verifiable building history (4/4).");
        }
        (true, false) => {
            earned += 3;
            explanations.push("Portfolio URL provided (3/4). Adding GitHub handle would strengthen candidate signal.");
            missing.push("github_handle".to_string());
        }
        (false, true) => {
            earned += 3;
            explanations.push("GitHub handle provided (3/4). Adding a portfolio site would strengthen candidate signal.");
            missing.push("portfolio_url".to_string());
        }
        (false, false) => {
            earned += 1;
            explanations.push("Neither portfolio nor GitHub handle linked in profile (1/4). Adding public builder artifacts is recommended.");
            missing.push("public_builder_evidence".to_string());
        }
    }

    FactorScoreBreakdown {
        factor_id: "context_fit".to_string(),
        factor_name: "Opportunity Preference & Context Fit".to_string(),
        weight,
        earned_points: earned.min(weight),
        max_points: weight,
        is_available: true,
        explanation: explanations.join(" "),
        matched_items: vec![format!("format: {:?}", opportunity.format)],
        missing_items: missing,
        unavailable_reason: None,
    }
}

/// Evaluates comprehensive, explainable opportunity match score.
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
    let factor_exp = evaluate_experience_level_fit(profile.experience_level, rules, opportunity.category);
    let factor_time = evaluate_available_time_fit(
        profile.available_hours_per_week,
        opportunity.event_start_at,
        opportunity.event_end_at,
        opportunity.category,
    );
    let factor_context = evaluate_context_fit(profile, opportunity);

    let breakdowns = vec![
        factor_skills,
        factor_tech,
        factor_exp,
        factor_time,
        factor_context,
    ];

    // Compute total weights and coverage
    let mut total_weight = 0;
    let mut covered_weight = 0;
    let mut total_earned = 0;

    let mut strongest = Vec::new();
    let mut weakest = Vec::new();

    for f in &breakdowns {
        total_weight += f.weight;
        if f.is_available {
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

    let overall_score = total_earned.min(100);
    let coverage_percentage = if total_weight > 0 {
        ((covered_weight as f64 / total_weight as f64) * 100.0).round() as u32
    } else {
        0
    };

    let confidence = if coverage_percentage >= 80 {
        MatchConfidence::High
    } else if coverage_percentage >= 50 {
        MatchConfidence::Medium
    } else {
        MatchConfidence::Low
    };

    let elig_context = MatchEligibilityContext::from_assessment_status(eligibility_status);

    let (is_actionable, action_recommendation) = match elig_context {
        MatchEligibilityContext::Ineligible => (
            false,
            "INELIGIBLE: Despite fit scores, you do not meet one or more mandatory eligibility requirements. Review the eligibility assessment before spending time applying.".to_string(),
        ),
        MatchEligibilityContext::NeedsVerification => (
            false,
            "NEEDS VERIFICATION: Eligibility requirements are currently unconfirmed or missing documentation. Verify your qualifications before committing resources.".to_string(),
        ),
        MatchEligibilityContext::NotAssessed => (
            false,
            "ELIGIBILITY NOT ASSESSED: Run an eligibility assessment first to confirm participation criteria before relying on match recommendations.".to_string(),
        ),
        MatchEligibilityContext::Eligible => {
            if overall_score >= 80 {
                (
                    true,
                    "EXCELLENT MATCH: Your technical background, availability, and experience strongly align with this opportunity. Highly recommended for participation.".to_string(),
                )
            } else if overall_score >= 60 {
                (
                    true,
                    "STRONG MATCH: Good overall alignment with a few skill or technology gaps. Recommended with focused team preparation.".to_string(),
                )
            } else if overall_score >= 40 {
                (
                    true,
                    "MODERATE MATCH: Partial overlap. Consider partnering with teammates who cover the missing technical requirements.".to_string(),
                )
            } else {
                (
                    true,
                    "LOW MATCH: Significant gaps in primary stack and skill alignment. Substantial self-study or complementary teammates required.".to_string(),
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
    if profile.portfolio_url.is_none() || profile.github_handle.is_none() {
        improvement_recommendations.push(
            "Link public GitHub repositories and builder portfolio to strengthen candidate verification signal.".to_string(),
        );
    }
    if profile.available_hours_per_week < 15 {
        improvement_recommendations.push(
            "Increase weekly allocated hours or reserve dedicated time blocks during event milestones to improve execution feasibility.".to_string(),
        );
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
    use crate::opportunity::OpportunityStatus;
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

    // 1. Exact skill overlap
    #[test]
    fn test_exact_skill_overlap() {
        let user_skills = vec!["Rust".to_string(), "Distributed Systems".to_string()];
        let target_skills = vec!["Rust".to_string(), "Distributed Systems".to_string()];
        let res = evaluate_skills_overlap(&user_skills, &target_skills);

        assert_eq!(res.earned_points, 30);
        assert_eq!(res.matched_items.len(), 2);
        assert!(res.missing_items.is_empty());
    }

    // 2. Partial skill overlap
    #[test]
    fn test_partial_skill_overlap() {
        let user_skills = vec!["Rust".to_string()];
        let target_skills = vec!["Rust".to_string(), "Kubernetes".to_string()];
        let res = evaluate_skills_overlap(&user_skills, &target_skills);

        assert_eq!(res.earned_points, 15);
        assert_eq!(res.matched_items, vec!["rust".to_string()]);
        assert_eq!(res.missing_items, vec!["kubernetes".to_string()]);
    }

    // 3. No skill overlap
    #[test]
    fn test_no_skill_overlap() {
        let user_skills = vec!["Python".to_string(), "Django".to_string()];
        let target_skills = vec!["Rust".to_string(), "C++".to_string()];
        let res = evaluate_skills_overlap(&user_skills, &target_skills);

        assert_eq!(res.earned_points, 0);
        assert!(res.matched_items.is_empty());
        assert_eq!(res.missing_items.len(), 2);
    }

    // 4. Technology overlap
    #[test]
    fn test_technology_overlap() {
        let user_tech = vec!["Rust".to_string(), "PostgreSQL".to_string()];
        let opp_tech = vec!["Rust".to_string(), "PostgreSQL".to_string(), "Next.js".to_string(), "Docker".to_string()];
        let res = evaluate_technology_overlap(&user_tech, &opp_tech);

        // 2 of 4 matched = 50% of 25 = 13 (rounded)
        assert_eq!(res.earned_points, 13);
        assert_eq!(res.matched_items.len(), 2);
        assert_eq!(res.missing_items.len(), 2);
    }

    // 5. Case-insensitive matching
    #[test]
    fn test_case_insensitive_matching() {
        let user_tech = vec!["rUsT".to_string(), "  POSTGRESQL  ".to_string()];
        let opp_tech = vec!["rust".to_string(), "postgresql".to_string()];
        let res = evaluate_technology_overlap(&user_tech, &opp_tech);

        assert_eq!(res.earned_points, 25);
        assert_eq!(res.matched_items.len(), 2);
    }

    // 6. Duplicate skill handling
    #[test]
    fn test_duplicate_skill_handling() {
        let user_skills = vec!["Rust".to_string(), "rust".to_string(), " RUST ".to_string()];
        let target_skills = vec!["Rust".to_string(), "Golang".to_string()];
        let res = evaluate_skills_overlap(&user_skills, &target_skills);

        // User only matched 1 distinct skill of 2 -> 50% = 15/30
        assert_eq!(res.earned_points, 15);
        assert_eq!(res.matched_items.len(), 1);
    }

    // 7. Experience-level fit
    #[test]
    fn test_experience_level_fit() {
        let opp_id = Uuid::new_v4();
        let rule = EligibilityRule {
            id: Uuid::new_v4(),
            opportunity_id: opp_id,
            rule_category: RuleCategory::ExperienceLevel,
            rule_operator: RuleOperator::Gte,
            expected_value: serde_json::json!({ "min_level": "intermediate" }),
            is_mandatory: true,
            description: "Intermediate level".to_string(),
            created_at: Utc::now(),
        };

        // Advanced user applying for intermediate -> surplus fit = 13/15
        let res = evaluate_experience_level_fit(ExperienceLevel::Advanced, &[rule], OpportunityCategory::Hackathon);
        assert_eq!(res.earned_points, 13);
    }

    // 8. Available-time fit
    #[test]
    fn test_available_time_fit() {
        let now = Utc::now();
        let res_sufficient = evaluate_available_time_fit(
            25,
            now,
            now + Duration::days(3),
            OpportunityCategory::Hackathon,
        );
        assert_eq!(res_sufficient.earned_points, 15);

        let res_constrained = evaluate_available_time_fit(
            10,
            now,
            now + Duration::days(3),
            OpportunityCategory::Hackathon,
        );
        assert_eq!(res_constrained.earned_points, 5);
    }

    // 9. Missing profile attributes
    #[test]
    fn test_missing_profile_attributes() {
        let mut user = make_test_user(Uuid::new_v4());
        user.skills.clear();
        user.primary_technologies.clear();
        user.available_hours_per_week = 0;
        user.portfolio_url = None;
        user.github_handle = None;

        let opp = make_test_opportunity(Uuid::new_v4());
        let rule = make_skill_rule(opp.id, vec!["Rust"]);

        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[rule],
            &user,
            Some(AssessmentStatus::Eligible),
            Utc::now(),
        );

        assert!(score.overall_score < 30);
        assert!(!score.missing_skills.is_empty());
        assert!(!score.missing_technologies.is_empty());
    }

    // 10. Missing opportunity requirements
    #[test]
    fn test_missing_opportunity_requirements() {
        let user = make_test_user(Uuid::new_v4());
        let mut opp = make_test_opportunity(Uuid::new_v4());
        opp.technologies.clear(); // No technologies specified

        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[], // No skill rules
            &user,
            Some(AssessmentStatus::Eligible),
            Utc::now(),
        );

        // Skills (30) and Tech (25) unavailable -> coverage is (100 - 55) = 45% -> Low confidence
        assert_eq!(score.confidence, MatchConfidence::Low);
        assert_eq!(score.coverage_percentage, 45);
        assert_eq!(score.factor_breakdowns[0].is_available, false);
        assert_eq!(score.factor_breakdowns[1].is_available, false);
    }

    // 11. Zero denominator and empty input
    #[test]
    fn test_zero_denominator_empty_input() {
        let res_skill = evaluate_skills_overlap(&[], &[]);
        assert_eq!(res_skill.earned_points, 0);
        assert!(!res_skill.is_available);

        let res_tech = evaluate_technology_overlap(&[], &[]);
        assert_eq!(res_tech.earned_points, 0);
        assert!(!res_tech.is_available);
    }

    // 12. Score bounds from 0 to 100
    #[test]
    fn test_score_bounds_from_0_to_100() {
        let user = make_test_user(Uuid::new_v4());
        let opp = make_test_opportunity(Uuid::new_v4());
        let rule = make_skill_rule(opp.id, vec!["Rust", "Distributed Systems", "API Design"]);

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

    // 13. Factor weights summing to 100
    #[test]
    fn test_factor_weights_sum_to_100() {
        let user = make_test_user(Uuid::new_v4());
        let opp = make_test_opportunity(Uuid::new_v4());
        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[],
            &user,
            None,
            Utc::now(),
        );

        let sum_weights: u32 = score.factor_breakdowns.iter().map(|f| f.weight).sum();
        assert_eq!(sum_weights, 100);
    }

    // 14. Coverage calculation
    #[test]
    fn test_coverage_calculation() {
        let user = make_test_user(Uuid::new_v4());
        let mut opp = make_test_opportunity(Uuid::new_v4());
        opp.technologies.clear(); // -25 weight available

        let rule = make_skill_rule(opp.id, vec!["Rust"]); // +30 weight available

        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[rule],
            &user,
            Some(AssessmentStatus::Eligible),
            Utc::now(),
        );

        // Available: skills(30), exp(15), time(15), context(15) = 75%
        assert_eq!(score.coverage_percentage, 75);
    }

    // 15. Confidence calculation
    #[test]
    fn test_confidence_calculation() {
        let user = make_test_user(Uuid::new_v4());
        let opp = make_test_opportunity(Uuid::new_v4());
        let rule = make_skill_rule(opp.id, vec!["Rust"]);

        let score_full = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[rule],
            &user,
            Some(AssessmentStatus::Eligible),
            Utc::now(),
        );
        // Coverage 100% -> High
        assert_eq!(score_full.confidence, MatchConfidence::High);
    }

    // 16. Ineligible user handling
    #[test]
    fn test_ineligible_user_handling() {
        let user = make_test_user(Uuid::new_v4());
        let opp = make_test_opportunity(Uuid::new_v4());
        let rule = make_skill_rule(opp.id, vec!["Rust"]);

        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[rule],
            &user,
            Some(AssessmentStatus::Ineligible),
            Utc::now(),
        );

        assert_eq!(score.eligibility_status, MatchEligibilityContext::Ineligible);
        assert_eq!(score.is_actionable, false);
        assert!(score.action_recommendation.contains("INELIGIBLE"));
    }

    // 17. NEEDS_VERIFICATION handling
    #[test]
    fn test_needs_verification_handling() {
        let user = make_test_user(Uuid::new_v4());
        let opp = make_test_opportunity(Uuid::new_v4());
        let rule = make_skill_rule(opp.id, vec!["Rust"]);

        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[rule],
            &user,
            Some(AssessmentStatus::NeedsVerification),
            Utc::now(),
        );

        assert_eq!(score.eligibility_status, MatchEligibilityContext::NeedsVerification);
        assert_eq!(score.is_actionable, false);
        assert!(score.action_recommendation.contains("NEEDS VERIFICATION"));
    }

    // 18. No eligibility assessment handling
    #[test]
    fn test_no_eligibility_assessment_handling() {
        let user = make_test_user(Uuid::new_v4());
        let opp = make_test_opportunity(Uuid::new_v4());

        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[],
            &user,
            None,
            Utc::now(),
        );

        assert_eq!(score.eligibility_status, MatchEligibilityContext::NotAssessed);
        assert_eq!(score.is_actionable, false);
        assert!(score.action_recommendation.contains("ELIGIBILITY NOT ASSESSED"));
    }

    // 19. Deterministic repeated evaluation
    #[test]
    fn test_deterministic_repeated_evaluation() {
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
        assert_eq!(run1.missing_skills, run2.missing_skills);
        assert_eq!(run1.missing_technologies, run2.missing_technologies);
    }

    // 20. Missing factor explanations
    #[test]
    fn test_missing_factor_explanations() {
        let mut opp = make_test_opportunity(Uuid::new_v4());
        opp.technologies.clear();

        let user = make_test_user(Uuid::new_v4());
        let score = evaluate_opportunity_match(
            user.user_id,
            &opp,
            &[],
            &user,
            Some(AssessmentStatus::Eligible),
            Utc::now(),
        );

        assert_eq!(
            score.factor_breakdowns[0].unavailable_reason,
            Some("No target skills specified in opportunity rules.".to_string())
        );
        assert_eq!(
            score.factor_breakdowns[1].unavailable_reason,
            Some("No target technologies specified on opportunity.".to_string())
        );
    }
}
