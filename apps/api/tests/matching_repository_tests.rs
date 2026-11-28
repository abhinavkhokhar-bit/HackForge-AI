//! Integration tests for the deterministic opportunity matching repository and domain invariants.

use chrono::{Duration, NaiveDate, Utc};
use domain::eligibility::{AssessmentStatus, EligibilityRule, RuleCategory, RuleOperator};
use domain::matching::{
    evaluate_available_time_fit, evaluate_context_fit, evaluate_experience_level_fit,
    evaluate_opportunity_match, evaluate_skills_overlap, evaluate_technology_overlap,
    FactorDataStatus, MatchConfidence, MatchEligibilityContext, OpportunityMatchScore,
};
use domain::opportunity::{Opportunity, OpportunityCategory, OpportunityFormat, OpportunityStatus};
use domain::profile::{DegreeLevel, ExperienceLevel, UserProfile};
use uuid::Uuid;

fn make_test_user(user_id: Uuid) -> UserProfile {
    UserProfile {
        user_id,
        full_name: "Grace Hopper".to_string(),
        country_code: "US".to_string(),
        residence_region: Some("New York".to_string()),
        birth_date: NaiveDate::from_ymd_opt(1995, 12, 9).unwrap(),
        is_student: false,
        academic_institution: Some("Yale".to_string()),
        graduation_year: Some(2017),
        degree_level: Some(DegreeLevel::Masters),
        skills: vec![
            "Systems Architecture".to_string(),
            "Rust".to_string(),
            "Compilers".to_string(),
        ],
        primary_technologies: vec![
            "Rust".to_string(),
            "PostgreSQL".to_string(),
            "Docker".to_string(),
        ],
        experience_level: ExperienceLevel::Expert,
        available_hours_per_week: 30,
        portfolio_url: Some("https://hopper.dev".to_string()),
        github_handle: Some("ghopper".to_string()),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

fn make_test_opportunity(opp_id: Uuid) -> Opportunity {
    let now = Utc::now();
    Opportunity {
        id: opp_id,
        slug: "systems-innovation-2026".to_string(),
        title: "Systems Innovation Hackathon 2026".to_string(),
        organization_name: "Systems Collective".to_string(),
        short_description: "Build robust low-level systems".to_string(),
        full_description: "A hackathon dedicated to robust, type-safe infrastructure.".to_string(),
        format: OpportunityFormat::Online,
        category: OpportunityCategory::Hackathon,
        website_url: Some("https://systemsinnovation.dev".to_string()),
        application_url: Some("https://systemsinnovation.dev/apply".to_string()),
        location_city: None,
        location_country_code: None,
        total_prize_pool_usd: 100000.0,
        registration_start_at: now - Duration::days(5),
        submission_deadline_at: now + Duration::days(15),
        event_start_at: now,
        event_end_at: now + Duration::days(3),
        is_featured: true,
        status: OpportunityStatus::Active,
        verified_at: Some(now),
        verified_by: Some("Lead Curator".to_string()),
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

#[test]
fn test_property_full_requirements_yields_high_score_and_high_coverage() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let opp = make_test_opportunity(opp_id);

    let skill_rule = EligibilityRule {
        id: Uuid::new_v4(),
        opportunity_id: opp_id,
        rule_category: RuleCategory::SkillTechnology,
        rule_operator: RuleOperator::ContainsAll,
        expected_value: serde_json::json!({
            "skills": ["Rust", "Systems Architecture"]
        }),
        is_mandatory: true,
        description: "Target skills".to_string(),
        created_at: Utc::now(),
    };

    let exp_rule = EligibilityRule {
        id: Uuid::new_v4(),
        opportunity_id: opp_id,
        rule_category: RuleCategory::ExperienceLevel,
        rule_operator: RuleOperator::Gte,
        expected_value: serde_json::json!({
            "min_experience_level": "Senior"
        }),
        is_mandatory: false,
        description: "Senior level".to_string(),
        created_at: Utc::now(),
    };

    let time_rule = EligibilityRule {
        id: Uuid::new_v4(),
        opportunity_id: opp_id,
        rule_category: RuleCategory::Custom,
        rule_operator: RuleOperator::Gte,
        expected_value: serde_json::json!({
            "required_hours_per_week": 20
        }),
        is_mandatory: false,
        description: "20 hours per week".to_string(),
        created_at: Utc::now(),
    };

    let score = evaluate_opportunity_match(
        user_id,
        &opp,
        &[skill_rule, exp_rule, time_rule],
        &user,
        Some(AssessmentStatus::Eligible),
        Utc::now(),
    );

    assert_eq!(score.overall_score, 100, "Expected 100, got {}", score.overall_score);
    // 30 (skills) + 25 (tech) + 15 (exp) + 15 (time) = 85% coverage
    assert_eq!(score.coverage_percentage, 85);
    assert_eq!(score.confidence, MatchConfidence::High);
    assert_eq!(score.eligibility_status, MatchEligibilityContext::Eligible);
    assert!(score.is_actionable);
    assert!(score.action_recommendation.contains("EXCELLENT FIT"));
    assert!(score.missing_skills.is_empty());
    assert!(score.missing_technologies.is_empty());
}

#[test]
fn test_property_insufficient_data_coverage_is_not_actionable() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let mut opp = make_test_opportunity(opp_id);
    opp.technologies.clear(); // No tech (weight 25 unavailable)

    // Only skills rule present (weight 30 = 30% coverage < 40%)
    let skill_rule = EligibilityRule {
        id: Uuid::new_v4(),
        opportunity_id: opp_id,
        rule_category: RuleCategory::SkillTechnology,
        rule_operator: RuleOperator::ContainsAll,
        expected_value: serde_json::json!({
            "skills": ["Rust"]
        }),
        is_mandatory: true,
        description: "Target skills".to_string(),
        created_at: Utc::now(),
    };

    let score = evaluate_opportunity_match(
        user_id,
        &opp,
        &[skill_rule],
        &user,
        Some(AssessmentStatus::Eligible),
        Utc::now(),
    );

    assert_eq!(score.coverage_percentage, 30);
    assert_eq!(score.confidence, MatchConfidence::Low);
    assert_eq!(score.is_actionable, false, "Coverage < 40% must NOT be actionable");
    assert!(score.action_recommendation.contains("INSUFFICIENT DATA"));
}

#[test]
fn test_property_distinguishes_unknown_profile_and_opportunity_data() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let mut user = make_test_user(user_id);
    user.skills.clear();
    let opp = make_test_opportunity(opp_id);

    let skill_rule = EligibilityRule {
        id: Uuid::new_v4(),
        opportunity_id: opp_id,
        rule_category: RuleCategory::SkillTechnology,
        rule_operator: RuleOperator::ContainsAll,
        expected_value: serde_json::json!({
            "skills": ["Rust"]
        }),
        is_mandatory: true,
        description: "Target skills".to_string(),
        created_at: Utc::now(),
    };

    let score = evaluate_opportunity_match(
        user_id,
        &opp,
        &[skill_rule],
        &user,
        Some(AssessmentStatus::Eligible),
        Utc::now(),
    );

    // Factor 1 has skill rule on opp, but profile has empty skills
    assert_eq!(score.factor_breakdowns[0].status, FactorDataStatus::UnknownProfileData);
    assert_eq!(score.factor_breakdowns[0].is_available, false);

    // Factor 3 has no experience rule on opportunity
    assert_eq!(score.factor_breakdowns[2].status, FactorDataStatus::UnknownOpportunityData);
    assert_eq!(score.factor_breakdowns[2].is_available, false);

    // Factor 5 is deactivated
    assert_eq!(score.factor_breakdowns[4].status, FactorDataStatus::NotApplicable);
    assert_eq!(score.factor_breakdowns[4].is_available, false);
}

#[test]
fn test_property_ineligible_user_never_actionable() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let opp = make_test_opportunity(opp_id);

    let score = evaluate_opportunity_match(
        user_id,
        &opp,
        &[],
        &user,
        Some(AssessmentStatus::Ineligible),
        Utc::now(),
    );

    assert_eq!(score.eligibility_status, MatchEligibilityContext::Ineligible);
    assert_eq!(score.is_actionable, false, "Ineligible user must NOT be actionable");
    assert!(score.action_recommendation.contains("INELIGIBLE"));
}

#[test]
fn test_property_needs_verification_requires_warning() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let opp = make_test_opportunity(opp_id);

    let score = evaluate_opportunity_match(
        user_id,
        &opp,
        &[],
        &user,
        Some(AssessmentStatus::NeedsVerification),
        Utc::now(),
    );

    assert_eq!(score.eligibility_status, MatchEligibilityContext::NeedsVerification);
    assert_eq!(score.is_actionable, false);
    assert!(score.action_recommendation.contains("NEEDS VERIFICATION"));
}

#[test]
fn test_property_empty_technologies_lowers_coverage() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let mut opp = make_test_opportunity(opp_id);
    opp.technologies.clear(); // Empty target technologies

    let score = evaluate_opportunity_match(
        user_id,
        &opp,
        &[],
        &user,
        Some(AssessmentStatus::Eligible),
        Utc::now(),
    );

    assert_eq!(score.factor_breakdowns[1].is_available, false);
    assert_eq!(score.factor_breakdowns[1].status, FactorDataStatus::UnknownOpportunityData);
    assert_eq!(
        score.factor_breakdowns[1].unavailable_reason,
        Some("No target technologies specified on opportunity.".to_string())
    );
}

#[test]
fn test_property_deterministic_idempotence() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let opp = make_test_opportunity(opp_id);
    let now = Utc::now();

    let run1 = evaluate_opportunity_match(
        user_id,
        &opp,
        &[],
        &user,
        Some(AssessmentStatus::Eligible),
        now,
    );
    let run2 = evaluate_opportunity_match(
        user_id,
        &opp,
        &[],
        &user,
        Some(AssessmentStatus::Eligible),
        now,
    );

    assert_eq!(run1.overall_score, run2.overall_score);
    assert_eq!(run1.coverage_percentage, run2.coverage_percentage);
    assert_eq!(run1.confidence, run2.confidence);
    assert_eq!(run1.is_actionable, run2.is_actionable);
    assert_eq!(run1.factor_breakdowns, run2.factor_breakdowns);
}
