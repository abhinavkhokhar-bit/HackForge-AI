//! Integration tests for the deterministic eligibility assessment repository and API contracts.

use domain::eligibility::{
    calculate_age, evaluate_assessment, evaluate_assessment_with_policy, evaluate_rule,
    evaluate_rule_with_policy, AssessmentStatus, EligibilityAssessment, EligibilityRule,
    EvidenceEvaluationStatus, EvidencePolicy, PrivacyProfileSnapshot, RequirementFinding,
    RequirementOutcome, RuleCategory, RuleEvidenceFinding, RuleOperator,
};
use domain::profile::{DegreeLevel, ExperienceLevel, UserProfile};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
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
        source_verification_status: Some("verified".to_string()),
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
    assert_eq!(finding.evidence_status, Some(EvidenceEvaluationStatus::VerifiedFresh));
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

#[test]
fn test_mandatory_missing_evidence_downgrades_to_manual_review_and_needs_verification() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let now = Utc::now();
    let evidence_map = HashMap::new(); // Zero evidence attached

    let rule = EligibilityRule {
        id: Uuid::new_v4(),
        opportunity_id: opp_id,
        rule_category: RuleCategory::AgeLimit,
        rule_operator: RuleOperator::Gte,
        expected_value: serde_json::json!({ "min_age": 18 }),
        is_mandatory: true,
        description: "Must be at least 18 years old".to_string(),
        created_at: now,
    };

    let profile = create_test_profile(user_id); // Age 28 >= 18
    let assessment = evaluate_assessment(user_id, opp_id, &[rule], &evidence_map, &profile, now);

    // Profile criterion matches, but lack of primary evidence must NOT yield ELIGIBLE
    assert_ne!(
        assessment.status,
        AssessmentStatus::Eligible,
        "Invariant violated: Rule satisfied without evidence produced ELIGIBLE"
    );
    assert_eq!(assessment.status, AssessmentStatus::NeedsVerification);
    assert_eq!(assessment.detailed_findings[0].outcome, RequirementOutcome::NeedsManualReview);
    assert_eq!(
        assessment.detailed_findings[0].evidence_status,
        Some(EvidenceEvaluationStatus::MissingEvidence)
    );
}

#[test]
fn test_mandatory_stale_evidence_downgrades_to_needs_verification() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let now = Utc::now();
    let rule_id = Uuid::new_v4();

    let rule = EligibilityRule {
        id: rule_id,
        opportunity_id: opp_id,
        rule_category: RuleCategory::AgeLimit,
        rule_operator: RuleOperator::Gte,
        expected_value: serde_json::json!({ "min_age": 18 }),
        is_mandatory: true,
        description: "Must be at least 18 years old".to_string(),
        created_at: now,
    };

    let stale_evidence = RuleEvidenceFinding {
        evidence_id: Uuid::new_v4(),
        source_id: Uuid::new_v4(),
        source_url: Some("https://rules.hackforge.dev/archive".to_string()),
        source_title: Some("Old Rules Document".to_string()),
        source_verification_status: Some("verified".to_string()),
        verbatim_text: "Age must be >= 18".to_string(),
        section_reference: Some("Sec 2".to_string()),
        confidence_level: "high".to_string(),
        verified_at: now - Duration::days(200), // > 180 days old!
    };

    let mut evidence_map = HashMap::new();
    evidence_map.insert(rule_id, vec![stale_evidence]);

    let profile = create_test_profile(user_id);
    let assessment = evaluate_assessment(user_id, opp_id, &[rule], &evidence_map, &profile, now);

    assert_eq!(
        assessment.status,
        AssessmentStatus::NeedsVerification,
        "Freshness invariant: Stale evidence (>180 days) must produce NEEDS_VERIFICATION"
    );
    assert_eq!(
        assessment.detailed_findings[0].evidence_status,
        Some(EvidenceEvaluationStatus::StaleEvidence)
    );
    assert_eq!(assessment.detailed_findings[0].outcome, RequirementOutcome::NeedsManualReview);
}

#[test]
fn test_optional_rule_failure_does_not_disqualify() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let now = Utc::now();
    let mandatory_id = Uuid::new_v4();
    let optional_id = Uuid::new_v4();

    let mandatory_rule = EligibilityRule {
        id: mandatory_id,
        opportunity_id: opp_id,
        rule_category: RuleCategory::CountryRestriction,
        rule_operator: RuleOperator::InSet,
        expected_value: serde_json::json!({ "countries": ["US"] }),
        is_mandatory: true,
        description: "Must reside in US".to_string(),
        created_at: now,
    };

    let optional_rule = EligibilityRule {
        id: optional_id,
        opportunity_id: opp_id,
        rule_category: RuleCategory::RequiredSkills,
        rule_operator: RuleOperator::ContainsAny,
        expected_value: serde_json::json!({ "skills": ["Quantum Computing", "Haskell"] }),
        is_mandatory: false, // OPTIONAL recommendation / preferred skill
        description: "Quantum Computing background preferred".to_string(),
        created_at: now,
    };

    let fresh_evidence = RuleEvidenceFinding {
        evidence_id: Uuid::new_v4(),
        source_id: Uuid::new_v4(),
        source_url: Some("https://rules.hackforge.dev/rules".to_string()),
        source_title: Some("Official Guide".to_string()),
        source_verification_status: Some("verified".to_string()),
        verbatim_text: "Residents of the United States are eligible.".to_string(),
        section_reference: Some("Section 1".to_string()),
        confidence_level: "high".to_string(),
        verified_at: now,
    };

    let mut evidence_map = HashMap::new();
    evidence_map.insert(mandatory_id, vec![fresh_evidence]);

    let profile = create_test_profile(user_id); // Has Rust and Systems Architecture, but not Quantum Computing
    let assessment = evaluate_assessment(
        user_id,
        opp_id,
        &[mandatory_rule, optional_rule],
        &evidence_map,
        &profile,
        now,
    );

    assert_eq!(
        assessment.status,
        AssessmentStatus::Eligible,
        "Aggregation invariant: Failure of optional criteria must not disqualify candidate when all mandatory pass"
    );
    assert_eq!(assessment.detailed_findings[1].outcome, RequirementOutcome::NotSatisfied);
    assert!(!assessment.detailed_findings[1].is_mandatory);
    assert!(assessment.summary_reason.contains("optional criteria"));
}

#[test]
fn test_privacy_profile_snapshot_excludes_pii() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let now = Utc::now();
    let rule_id = Uuid::new_v4();

    let rule = EligibilityRule {
        id: rule_id,
        opportunity_id: opp_id,
        rule_category: RuleCategory::CountryRestriction,
        rule_operator: RuleOperator::InSet,
        expected_value: serde_json::json!({ "countries": ["US"] }),
        is_mandatory: true,
        description: "Must reside in US".to_string(),
        created_at: now,
    };

    let evidence = RuleEvidenceFinding {
        evidence_id: Uuid::new_v4(),
        source_id: Uuid::new_v4(),
        source_url: Some("https://rules.hackforge.dev/tos".to_string()),
        source_title: Some("Rules".to_string()),
        source_verification_status: Some("verified".to_string()),
        verbatim_text: "US only".to_string(),
        section_reference: None,
        confidence_level: "high".to_string(),
        verified_at: now,
    };

    let mut evidence_map = HashMap::new();
    evidence_map.insert(rule_id, vec![evidence]);

    let profile = create_test_profile(user_id);
    let assessment = evaluate_assessment(user_id, opp_id, &[rule], &evidence_map, &profile, now);

    let snapshot_str = assessment.profile_snapshot.to_string();

    // Verify PII exclusion
    assert!(!snapshot_str.contains("Margaret Hamilton"), "Full name leaked into snapshot!");
    assert!(!snapshot_str.contains("1998-08-17"), "Raw birth date leaked into snapshot!");
    assert!(!snapshot_str.contains("https://margaret.dev"), "Portfolio URL leaked into snapshot!");
    assert!(!snapshot_str.contains("mhamilton"), "GitHub handle leaked into snapshot!");

    // Verify sanitized audit fields exist
    assert!(snapshot_str.contains("\"country_code\":\"US\""));
    assert!(snapshot_str.contains("\"derived_age_years\":28"));
    assert!(snapshot_str.contains("\"is_student\":false"));
    assert!(snapshot_str.contains("\"graduation_year\":2020"));
    assert!(snapshot_str.contains("\"degree_level\":\"undergraduate\""));
    assert!(snapshot_str.contains("\"experience_level\":\"expert\""));
    assert!(snapshot_str.contains("\"evaluated_skill_count\":2"));
}
