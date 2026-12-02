//! Unit and domain invariant tests for the Evidence-Grounded Strategy Intelligence Engine.

use chrono::{Duration, NaiveDate, Utc};
use domain::eligibility::{AssessmentStatus, EligibilityRule, RuleCategory, RuleOperator};
use domain::matching::{MatchConfidence, MatchEligibilityContext, OpportunityMatchScore};
use domain::opportunity::{Opportunity, OpportunityCategory, OpportunityFormat, OpportunitySource, OpportunityStatus, RequirementEvidence, SourceType, SourceVerificationStatus};
use domain::profile::{DegreeLevel, ExperienceLevel, UserProfile};
use domain::strategy::{
    generate_deterministic_strategy, GenerationMode, InformationProvenance, RequirementCoverageStatus,
};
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
        short_description: "Build robust low-level systems with verified type-safety.".to_string(),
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
fn test_property_eligible_user_yields_actionable_strategy() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let opp = make_test_opportunity(opp_id);

    let rule = EligibilityRule {
        id: Uuid::new_v4(),
        opportunity_id: opp_id,
        rule_category: RuleCategory::SkillTechnology,
        rule_operator: RuleOperator::Contains,
        expected_value: serde_json::json!({
            "skills": ["Rust"]
        }),
        is_mandatory: true,
        description: "Must demonstrate Rust programming proficiency".to_string(),
        created_at: Utc::now(),
    };

    let strategy = generate_deterministic_strategy(
        Uuid::new_v4(),
        user_id,
        &opp,
        &[rule],
        &[],
        &[],
        Some(&user),
        Some(AssessmentStatus::Eligible),
        None,
        GenerationMode::Deterministic,
        Utc::now(),
    );

    assert!(strategy.is_actionable, "Eligible user must have actionable strategy");
    assert_eq!(strategy.eligibility_context, MatchEligibilityContext::Eligible);
    assert_eq!(strategy.generation_mode, GenerationMode::Deterministic);
    assert_eq!(strategy.concepts.len(), 2);
    assert_eq!(strategy.recommended_concept_id, "concept-1");
    assert!(!strategy.mvp_definition.must_build.is_empty());
    assert_eq!(strategy.implementation_roadmap.len(), 3);
    assert!(!strategy.traceability_matrix.is_empty());
    assert_eq!(strategy.traceability_matrix[0].coverage_status, RequirementCoverageStatus::Addressed);
}

#[test]
fn test_property_ineligible_user_never_actionable() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let opp = make_test_opportunity(opp_id);

    let strategy = generate_deterministic_strategy(
        Uuid::new_v4(),
        user_id,
        &opp,
        &[],
        &[],
        &[],
        Some(&user),
        Some(AssessmentStatus::Ineligible),
        None,
        GenerationMode::Deterministic,
        Utc::now(),
    );

    assert_eq!(strategy.is_actionable, false, "Ineligible user must NOT be actionable");
    assert_eq!(strategy.eligibility_context, MatchEligibilityContext::Ineligible);
    assert!(strategy.advisory_warnings.iter().any(|w| w.contains("INELIGIBLE")));
}

#[test]
fn test_property_needs_verification_requires_warning() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let opp = make_test_opportunity(opp_id);

    let strategy = generate_deterministic_strategy(
        Uuid::new_v4(),
        user_id,
        &opp,
        &[],
        &[],
        &[],
        Some(&user),
        Some(AssessmentStatus::NeedsVerification),
        None,
        GenerationMode::Deterministic,
        Utc::now(),
    );

    assert_eq!(strategy.is_actionable, false);
    assert_eq!(strategy.eligibility_context, MatchEligibilityContext::NeedsVerification);
    assert!(strategy.advisory_warnings.iter().any(|w| w.contains("REQUIRES VERIFICATION")));
}

#[test]
fn test_property_low_matching_coverage_triggers_advisory() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let opp = make_test_opportunity(opp_id);

    let dummy_match = OpportunityMatchScore {
        id: Uuid::new_v4(),
        user_id,
        opportunity_id: opp_id,
        overall_score: 90,
        coverage_percentage: 30, // Low coverage (< 40%)
        confidence: MatchConfidence::Low,
        eligibility_status: MatchEligibilityContext::Eligible,
        is_actionable: false,
        action_recommendation: "Low coverage".to_string(),
        factor_breakdowns: Vec::new(),
        strongest_factors: Vec::new(),
        weakest_factors: Vec::new(),
        missing_skills: Vec::new(),
        missing_technologies: Vec::new(),
        improvement_recommendations: Vec::new(),
        calculated_at: Utc::now(),
        algorithm_version: "1.1.0".to_string(),
    };

    let strategy = generate_deterministic_strategy(
        Uuid::new_v4(),
        user_id,
        &opp,
        &[],
        &[],
        &[],
        Some(&user),
        Some(AssessmentStatus::Eligible),
        Some(&dummy_match),
        GenerationMode::Deterministic,
        Utc::now(),
    );

    assert_eq!(strategy.is_actionable, false, "Low coverage match must make strategy provisional");
    assert!(strategy.advisory_warnings.iter().any(|w| w.contains("LOW DATA COVERAGE")));
}

#[test]
fn test_property_deterministic_idempotence() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let opp = make_test_opportunity(opp_id);
    let now = Utc::now();
    let strat_id = Uuid::new_v4();

    let run1 = generate_deterministic_strategy(
        strat_id,
        user_id,
        &opp,
        &[],
        &[],
        &[],
        Some(&user),
        Some(AssessmentStatus::Eligible),
        None,
        GenerationMode::Deterministic,
        now,
    );

    let run2 = generate_deterministic_strategy(
        strat_id,
        user_id,
        &opp,
        &[],
        &[],
        &[],
        Some(&user),
        Some(AssessmentStatus::Eligible),
        None,
        GenerationMode::Deterministic,
        now,
    );

    assert_eq!(run1.id, run2.id);
    assert_eq!(run1.is_actionable, run2.is_actionable);
    assert_eq!(run1.concepts, run2.concepts);
    assert_eq!(run1.technical_architecture, run2.technical_architecture);
    assert_eq!(run1.mvp_definition, run2.mvp_definition);
    assert_eq!(run1.implementation_roadmap, run2.implementation_roadmap);
    assert_eq!(run1.traceability_matrix, run2.traceability_matrix);
}

#[test]
fn test_property_traceability_matrix_links_evidence_citations() {
    let user_id = Uuid::new_v4();
    let opp_id = Uuid::new_v4();
    let user = make_test_user(user_id);
    let opp = make_test_opportunity(opp_id);

    let source_id = Uuid::new_v4();
    let source = OpportunitySource {
        id: source_id,
        opportunity_id: opp_id,
        source_title: "Official Guidelines".to_string(),
        canonical_url: "https://systemsinnovation.dev/rules".to_string(),
        source_type: SourceType::PortalPage,
        source_publisher: Some("Systems Innovation".to_string()),
        retrieved_at: Utc::now(),
        verification_status: SourceVerificationStatus::Verified,
        notes: None,
        created_at: Utc::now(),
    };

    let rule_id = Uuid::new_v4();
    let rule = EligibilityRule {
        id: rule_id,
        opportunity_id: opp_id,
        rule_category: RuleCategory::CountryRestriction,
        rule_operator: RuleOperator::InSet,
        expected_value: serde_json::json!(["US", "CA"]),
        is_mandatory: true,
        description: "Open to residents of US and CA only".to_string(),
        created_at: Utc::now(),
    };

    let evidence_id = Uuid::new_v4();
    let evidence = RequirementEvidence {
        id: evidence_id,
        eligibility_rule_id: Some(rule_id),
        source_id,
        opportunity_id: Some(opp_id),
        verbatim_text: "Eligible countries: United States and Canada.".to_string(),
        section_reference: Some("Section 2.1".to_string()),
        confidence_level: "high".to_string(),
        verified_at: Utc::now(),
        created_at: Utc::now(),
    };

    let strategy = generate_deterministic_strategy(
        Uuid::new_v4(),
        user_id,
        &opp,
        &[rule],
        &[source],
        &[evidence],
        Some(&user),
        Some(AssessmentStatus::Eligible),
        None,
        GenerationMode::Deterministic,
        Utc::now(),
    );

    assert_eq!(strategy.traceability_matrix.len(), 1);
    let item = &strategy.traceability_matrix[0];
    assert_eq!(item.rule_id, Some(rule_id));
    assert!(item.source_or_evidence_reference.contains("Evidence"));
    assert_eq!(item.coverage_status, RequirementCoverageStatus::Addressed);

    let claim = &strategy.opportunity_understanding.extracted_requirements[0];
    assert_eq!(claim.provenance, InformationProvenance::VerifiedOrganizer);
}
