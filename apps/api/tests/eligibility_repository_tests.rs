//! Integration tests for the deterministic eligibility assessment repository and API contracts.

use domain::eligibility::{
    calculate_age, evaluate_assessment, evaluate_rule, AssessmentStatus, EligibilityAssessment,
    EligibilityRule, RequirementFinding, RequirementOutcome, RuleCategory, RuleEvidenceFinding,
    RuleOperator,
};
use domain::profile::{DegreeLevel, ExperienceLevel, UserProfile};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use std::collections::HashMap;
use uuid::Uuid;

fn create_test_profile(user_id: Uuid) -> UserProfile {
    UserProfile {
        user_id,
        full_name: "Margaret Hamilton".to_string(),
        country_code: "US".to_string(),
        residence_region: Some("Massachusetts".to_string()),
        birth_date: NaiveDate::from_ymd_opt(1998, 8, 17).unwrap(), // Age 28 in 2026
        is_student: false,
        academic_institution: Some("MIT".to_string()),
        graduation_year: Some(2020),
        degree_level: Some(DegreeLevel::Undergraduate),
        skills: vec!["Rust".to_string(), "Systems Architecture".to_string()],
        primary_technologies: vec!["Rust".to_string(), "PostgreSQL".to_string()],
        experience_level: ExperienceLevel::Expert,
        available_hours_per_week: 25,
        portfolio_url: Some("https://margaret.dev".to_string()),
        github_handle: Some("mhamilton".to_string()),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

#[test]
fn test_property_missing_data_never_produces_eligible() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let now = Utc::now();
    let evidence_map = HashMap::new();

    let rule_grad = EligibilityRule {
        id: Uuid::new_v4(),
        opportunity_id: opp_id,
        rule_category: RuleCategory::GraduationYear,
        rule_operator: RuleOperator::Between,
        expected_value: serde_json::json!({ "min_year": 2024, "max_year": 2028 }),
        is_mandatory: true,
        description: "Class of 2024-2028".to_string(),
        created_at: now,
    };

    let mut profile = create_test_profile(user_id);
    profile.graduation_year = None; // Missing graduation year

    let assessment = evaluate_assessment(user_id, opp_id, &[rule_grad], &evidence_map, &profile, now);
    assert_ne!(
        assessment.status,
        AssessmentStatus::Eligible,
        "Critical Invariant Violated: Missing profile field produced ELIGIBLE"
    );
    assert_eq!(assessment.status, AssessmentStatus::NeedsVerification);
}

#[test]
fn test_property_ineligible_dominance_over_unknown_and_satisfied() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let now = Utc::now();
    let evidence_map = HashMap::new();

    let rule_satisfied = EligibilityRule {
        id: Uuid::new_v4(),
        opportunity_id: opp_id,
        rule_category: RuleCategory::CountryRestriction,
        rule_operator: RuleOperator::InSet,
        expected_value: serde_json::json!({ "countries": ["US", "CA"] }),
        is_mandatory: true,
        description: "US or CA".to_string(),
        created_at: now,
    };

    let rule_ineligible = EligibilityRule {
        id: Uuid::new_v4(),
        opportunity_id: opp_id,
        rule_category: RuleCategory::AgeLimit,
        rule_operator: RuleOperator::Lte,
        expected_value: serde_json::json!({ "max_age": 22 }),
        is_mandatory: true,
        description: "Must be 22 or younger".to_string(),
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

    let profile = create_test_profile(user_id); // age 28 -> fails rule_ineligible
    let assessment = evaluate_assessment(
        user_id,
        opp_id,
        &[rule_satisfied, rule_ineligible, rule_unknown],
        &evidence_map,
        &profile,
        now,
    );

    assert_eq!(
        assessment.status,
        AssessmentStatus::Ineligible,
        "Precedence invariant: NOT_SATISFIED must dominate UNKNOWN"
    );
}

#[test]
fn test_property_zero_rules_requires_verification() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let now = Utc::now();
    let evidence_map = HashMap::new();
    let profile = create_test_profile(user_id);

    let assessment = evaluate_assessment(user_id, opp_id, &[], &evidence_map, &profile, now);
    assert_eq!(
        assessment.status,
        AssessmentStatus::NeedsVerification,
        "Invariant: Opportunity with 0 rules must return NEEDS_VERIFICATION, never ELIGIBLE"
    );
}

#[test]
fn test_evidence_linkage_preserves_citations() {
    let opp_id = Uuid::new_v4();
    let rule_id = Uuid::new_v4();
    let now = Utc::now();

    let rule = EligibilityRule {
        id: rule_id,
        opportunity_id: opp_id,
        rule_category: RuleCategory::AgeLimit,
        rule_operator: RuleOperator::Gte,
        expected_value: serde_json::json!({ "min_age": 18 }),
        is_mandatory: true,
        description: "At least 18 years of age".to_string(),
        created_at: now,
    };

    let evidence_item = RuleEvidenceFinding {
        evidence_id: Uuid::new_v4(),
        source_id: Uuid::new_v4(),
        source_url: Some("https://rules.hackforge.dev/tos".to_string()),
        source_title: Some("Official Contest Rules".to_string()),
        verbatim_text: "All participants must be at least 18 years of age at the time of entry.".to_string(),
        section_reference: Some("Section 2.1 - Eligibility".to_string()),
        confidence_level: "high".to_string(),
        verified_at: now,
    };

    let profile = create_test_profile(Uuid::new_v4());
    let finding = evaluate_rule(&rule, &[evidence_item.clone()], &profile, now.date_naive());

    assert_eq!(finding.outcome, RequirementOutcome::Satisfied);
    assert!(finding.has_evidence);
    assert_eq!(finding.evidence.len(), 1);
    assert_eq!(finding.evidence[0].section_reference, Some("Section 2.1 - Eligibility".to_string()));
}

#[test]
fn test_unsupported_or_custom_rule_returns_manual_review() {
    let opp_id = Uuid::new_v4();
    let rule = EligibilityRule {
        id: Uuid::new_v4(),
        opportunity_id: opp_id,
        rule_category: RuleCategory::PriorCodeIp,
        rule_operator: RuleOperator::BooleanFlag,
        expected_value: serde_json::json!({ "require_fresh_code": true }),
        is_mandatory: true,
        description: "All code must be written during the event".to_string(),
        created_at: Utc::now(),
    };

    let profile = create_test_profile(Uuid::new_v4());
    let finding = evaluate_rule(&rule, &[], &profile, Utc::now().date_naive());

    assert_eq!(finding.outcome, RequirementOutcome::NeedsManualReview);
    assert!(!finding.has_evidence);
    assert!(finding.reason.contains("No primary verification evidence attached"));
}
