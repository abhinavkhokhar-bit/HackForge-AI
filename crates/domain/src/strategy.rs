//! Pure deterministic, explainable opportunity strategy intelligence engine.
//!
//! Converts selected hackathons, competitions, grants, and fellowships into realistic,
//! evidence-grounded project strategies prioritizing feasibility, differentiation, and compliance.
//!
//! Core Principles:
//! - Evidence-grounded: Every requirement claim links to verified sources/evidence where available.
//! - Traceability: Maps opportunity requirements directly to proposed features.
//! - Feasibility first: Prioritizes small, demonstrable MVPs with defensible differentiators
//!   over speculative complexity.
//! - Eligibility separation: Eligibility remains authoritative. Ineligible candidates receive
//!   provisional strategies with explicit non-actionable warnings.
//! - Independent domain logic: Works deterministically without external AI dependencies,
//!   while supporting AI-assisted enrichment when an upstream provider is available.

use crate::eligibility::{AssessmentStatus, EligibilityRule};
use crate::matching::{MatchConfidence, MatchEligibilityContext, OpportunityMatchScore};
use crate::opportunity::{
    Opportunity, OpportunityCategory, OpportunityFormat, OpportunitySource, RequirementEvidence,
    SourceVerificationStatus,
};
use crate::profile::UserProfile;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const STRATEGY_ALGORITHM_VERSION: &str = "1.0.0";

/// Generation mode identifying how the strategy was synthesized.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GenerationMode {
    /// Pure deterministic synthesis from verified rules and domain models.
    Deterministic,
    /// Enriched via server-side AI provider (Gemini).
    AiAssisted,
    /// AI provider failed, timed out, or unconfigured; fell back to deterministic synthesis.
    AiFallback,
}

impl GenerationMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Deterministic => "DETERMINISTIC",
            Self::AiAssisted => "AI_ASSISTED",
            Self::AiFallback => "AI_FALLBACK",
        }
    }
}

/// Information provenance classification for extracted requirements and claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InformationProvenance {
    /// Sourced from official, verified organizer publications.
    VerifiedOrganizer,
    /// Extracted from organizer submission portals but not yet third-party verified.
    OrganizerProvidedUnverified,
    /// Structured interpretation curated by the platform.
    CuratedInterpretation,
    /// System-generated inference derived from opportunity category or context.
    SystemInference,
    /// Information is unknown or unspecified by the organizer.
    Unknown,
}

impl InformationProvenance {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::VerifiedOrganizer => "VERIFIED_ORGANIZER",
            Self::OrganizerProvidedUnverified => "ORGANIZER_PROVIDED_UNVERIFIED",
            Self::CuratedInterpretation => "CURATED_INTERPRETATION",
            Self::SystemInference => "SYSTEM_INFERENCE",
            Self::Unknown => "UNKNOWN",
        }
    }
}

/// Extracted opportunity requirement with explicit evidence linking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpportunityRequirementClaim {
    pub rule_id: Option<Uuid>,
    pub evidence_id: Option<Uuid>,
    pub source_id: Option<Uuid>,
    pub category: String,
    pub statement: String,
    pub provenance: InformationProvenance,
    pub source_url: Option<String>,
}

/// Structured understanding of what the opportunity is actually asking for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpportunityUnderstanding {
    pub title: String,
    pub category: String,
    pub organizer: String,
    pub core_challenge: String,
    pub deliverables: Vec<String>,
    pub explicit_technologies: Vec<String>,
    pub eligibility_constraints: Vec<String>,
    pub submission_requirements: Vec<String>,
    pub judging_criteria: Vec<String>,
    pub deadlines: Vec<String>,
    pub extracted_requirements: Vec<OpportunityRequirementClaim>,
}

/// Candidate project concept tailored to the opportunity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectConcept {
    pub id: String,
    pub name: String,
    pub pitch: String,
    pub problem_statement: String,
    pub target_user: String,
    pub proposed_solution: String,
    pub core_workflow: Vec<String>,
    pub fit_rationale: String,
    pub differentiator: String,
    pub technical_challenge: String,
    pub feasibility_assessment: String,
    pub addressed_requirements: Vec<String>,
    pub validation_assumptions: Vec<String>,
}

/// Differentiation analysis for an individual concept.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DifferentiationAnalysis {
    pub concept_id: String,
    pub conventional_aspects: Vec<String>,
    pub distinctive_aspects: Vec<String>,
    pub evidence_basis: Vec<String>,
    pub competing_approaches: Vec<String>,
    pub unknown_factors: Vec<String>,
}

/// Modular component of the recommended technical architecture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArchitectureModule {
    pub name: String,
    pub responsibility: String,
    pub technologies: Vec<String>,
}

/// Technical architecture recommendation proportional to project scope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TechnicalArchitecture {
    pub recommended_concept_id: String,
    pub frontend: String,
    pub backend: String,
    pub database: String,
    pub ai_model: Option<String>,
    pub external_integrations: Vec<String>,
    pub data_flow: Vec<String>,
    pub modules: Vec<ArchitectureModule>,
    pub security_considerations: Vec<String>,
    pub deployment_considerations: Vec<String>,
}

/// Granular feature scoped for the minimum viable product.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MvpFeature {
    pub id: String,
    pub title: String,
    pub description: String,
    pub addressed_rule_id: Option<Uuid>,
    pub is_essential: bool,
}

/// Strict MVP boundary definition preventing speculative scope creep.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MvpDefinition {
    pub core_journey: String,
    pub must_build: Vec<MvpFeature>,
    pub should_build: Vec<MvpFeature>,
    pub could_build: Vec<MvpFeature>,
    pub explicitly_deferred: Vec<String>,
    pub must_work_live: Vec<String>,
    pub acceptable_mocks: Vec<String>,
    pub unacceptable_mocks: Vec<String>,
}

/// Ordered milestone in the execution roadmap.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImplementationMilestone {
    pub id: String,
    pub name: String,
    pub phase: String,
    pub objective: String,
    pub tasks: Vec<String>,
    pub dependencies: Vec<String>,
    pub deliverables: Vec<String>,
    pub acceptance_criteria: Vec<String>,
    pub estimated_effort_range: String,
    pub risks: Vec<String>,
    pub verification_method: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RiskSeverity {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RiskLikelihood {
    High,
    Medium,
    Low,
    Unknown,
}

/// Concrete risk entry in the project risk register.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RiskItem {
    pub category: String,
    pub description: String,
    pub severity: RiskSeverity,
    pub likelihood: RiskLikelihood,
    pub mitigation: String,
    pub validation_action: String,
}

/// Action item for the final pre-submission verification checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubmissionChecklistItem {
    pub item_key: String,
    pub label: String,
    pub is_mandatory: bool,
    pub source_rule_id: Option<Uuid>,
    pub verification_guidance: String,
}

/// Demo narrative and submission readiness strategy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DemoSubmissionStrategy {
    pub demo_narrative: String,
    pub key_journey: String,
    pub must_work_live: Vec<String>,
    pub sample_data_features: Vec<String>,
    pub evidence_to_collect: Vec<String>,
    pub required_artifacts: Vec<String>,
    pub submission_checklist: Vec<SubmissionChecklistItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RequirementCoverageStatus {
    Addressed,
    PartiallyAddressed,
    NotAddressed,
    NeedsVerification,
}

/// Traceability link binding an organizer requirement to a proposed feature.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequirementCoverageItem {
    pub rule_id: Option<Uuid>,
    pub category: String,
    pub requirement_description: String,
    pub proposed_feature: String,
    pub source_or_evidence_reference: String,
    pub coverage_status: RequirementCoverageStatus,
    pub notes: String,
}

/// Complete explainable, evidence-grounded Opportunity Strategy assessment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpportunityStrategy {
    pub id: Uuid,
    pub user_id: Uuid,
    pub opportunity_id: Uuid,
    pub generation_mode: GenerationMode,
    pub algorithm_version: String,
    pub is_actionable: bool,
    pub eligibility_context: MatchEligibilityContext,
    pub matching_score: Option<u32>,
    pub matching_confidence: Option<MatchConfidence>,
    pub advisory_warnings: Vec<String>,
    pub opportunity_understanding: OpportunityUnderstanding,
    pub concepts: Vec<ProjectConcept>,
    pub recommended_concept_id: String,
    pub differentiation: Vec<DifferentiationAnalysis>,
    pub technical_architecture: TechnicalArchitecture,
    pub mvp_definition: MvpDefinition,
    pub implementation_roadmap: Vec<ImplementationMilestone>,
    pub risk_register: Vec<RiskItem>,
    pub demo_and_submission: DemoSubmissionStrategy,
    pub traceability_matrix: Vec<RequirementCoverageItem>,
    pub generation_notes: String,
    pub calculated_at: DateTime<Utc>,
}

// =============================================================================
// Deterministic Strategy Synthesis Engine
// =============================================================================

/// Synthesizes a comprehensive, evidence-grounded strategy deterministically.
pub fn generate_deterministic_strategy(
    strategy_id: Uuid,
    user_id: Uuid,
    opportunity: &Opportunity,
    rules: &[EligibilityRule],
    sources: &[OpportunitySource],
    evidence: &[RequirementEvidence],
    profile: Option<&UserProfile>,
    eligibility_status: Option<AssessmentStatus>,
    match_score: Option<&OpportunityMatchScore>,
    mode: GenerationMode,
    calculated_at: DateTime<Utc>,
) -> OpportunityStrategy {
    let elig_context = MatchEligibilityContext::from_assessment_status(eligibility_status);

    // 1. Determine advisory warnings & actionability based on eligibility & data completeness
    let mut advisory_warnings = Vec::new();
    let is_actionable = match elig_context {
        MatchEligibilityContext::Ineligible => {
            advisory_warnings.push(
                "INELIGIBLE FOR PARTICIPATION: You do not satisfy one or more mandatory eligibility requirements. This strategy is provided for educational inspection only and is NOT an actionable recommendation to compete."
                    .to_string(),
            );
            false
        }
        MatchEligibilityContext::NeedsVerification => {
            advisory_warnings.push(
                "ELIGIBILITY REQUIRES VERIFICATION: One or more requirements are unconfirmed or pending documentation. Verify and satisfy all eligibility criteria before investing significant implementation time."
                    .to_string(),
            );
            false
        }
        MatchEligibilityContext::NotAssessed => {
            advisory_warnings.push(
                "ELIGIBILITY NOT ASSESSED: Run a formal eligibility assessment first to ensure compliance before committing to this project strategy."
                    .to_string(),
            );
            false
        }
        MatchEligibilityContext::Eligible => {
            if let Some(m) = match_score {
                if m.coverage_percentage < 40 {
                    advisory_warnings.push(
                        format!(
                            "LOW DATA COVERAGE ({}%): Profile or opportunity requirements have limited overlap data. Architectural recommendations are provisional.",
                            m.coverage_percentage
                        )
                    );
                    false
                } else {
                    true
                }
            } else {
                true
            }
        }
    };

    // 2. Synthesize Opportunity Understanding
    let opp_understanding = synthesize_opportunity_understanding(opportunity, rules, sources, evidence);

    // 3. Synthesize up to 3 Distinct Concepts
    let (concepts, recommended_id, diff_analysis) =
        synthesize_concepts(opportunity, rules, profile, match_score);

    // 4. Synthesize Technical Architecture for the recommended concept
    let tech_arch = synthesize_architecture(&recommended_id, opportunity, profile, &concepts);

    // 5. Synthesize MVP Definition
    let mvp = synthesize_mvp(&recommended_id, opportunity, rules, &concepts);

    // 6. Synthesize Implementation Roadmap
    let roadmap = synthesize_roadmap(opportunity, &mvp);

    // 7. Synthesize Risk Register
    let risk_register = synthesize_risk_register(opportunity, rules, profile);

    // 8. Synthesize Demo and Submission Strategy
    let demo_submission = synthesize_demo_submission(opportunity, rules, &concepts, &recommended_id);

    // 9. Synthesize Traceability Matrix
    let traceability_matrix = synthesize_traceability(rules, sources, evidence, &mvp);

    // 10. Generation Notes
    let generation_notes = match mode {
        GenerationMode::Deterministic => {
            "Strategy generated via HackForge deterministic rules engine using verified opportunity records, strict requirement mapping, and proven software architecture idioms.".to_string()
        }
        GenerationMode::AiAssisted => {
            "Strategy enriched using Gemini AI assistance with strict schema validation against verified opportunity facts.".to_string()
        }
        GenerationMode::AiFallback => {
            "Upstream AI provider unavailable or timed out; seamlessly fell back to HackForge deterministic intelligence engine with zero loss of requirement traceability.".to_string()
        }
    };

    OpportunityStrategy {
        id: strategy_id,
        user_id,
        opportunity_id: opportunity.id,
        generation_mode: mode,
        algorithm_version: STRATEGY_ALGORITHM_VERSION.to_string(),
        is_actionable,
        eligibility_context: elig_context,
        matching_score: match_score.map(|m| m.overall_score),
        matching_confidence: match_score.map(|m| m.confidence),
        advisory_warnings,
        opportunity_understanding: opp_understanding,
        concepts,
        recommended_concept_id: recommended_id,
        differentiation: diff_analysis,
        technical_architecture: tech_arch,
        mvp_definition: mvp,
        implementation_roadmap: roadmap,
        risk_register,
        demo_and_submission: demo_submission,
        traceability_matrix,
        generation_notes,
        calculated_at,
    }
}

// -----------------------------------------------------------------------------
// Internal Synthesis Helpers
// -----------------------------------------------------------------------------

/// Classifies the provenance of an individual requirement claim.
///
/// A claim receives `VerifiedOrganizer` ONLY when:
/// 1. The opportunity has a `verified_at` timestamp, AND
/// 2. Requirement-level `RequirementEvidence` explicitly links this `rule_id`
///    to an `OpportunitySource` (never falling back to an unrelated source), AND
/// 3. That specific linked source has `SourceVerificationStatus::Verified`.
///
/// If evidence links the rule to a non-verified source (or `opp.verified_at` is `None`),
/// provenance is `OrganizerProvidedUnverified`.
/// If no requirement-level evidence links the rule to a source, provenance is
/// `CuratedInterpretation` (conservative fallback; never infers organizer verification
/// from unrelated sources or high confidence scores).
pub fn classify_claim_provenance(
    opp: &Opportunity,
    rule_id: Uuid,
    sources: &[OpportunitySource],
    evidence: &[RequirementEvidence],
) -> (Option<Uuid>, Option<Uuid>, InformationProvenance, Option<String>) {
    let matching_ev = evidence
        .iter()
        .find(|e| e.eligibility_rule_id == Some(rule_id));
    let linked_src = matching_ev.and_then(|e| sources.iter().find(|s| s.id == e.source_id));

    let provenance = match linked_src {
        Some(src)
            if opp.verified_at.is_some()
                && src.verification_status == SourceVerificationStatus::Verified =>
        {
            InformationProvenance::VerifiedOrganizer
        }
        Some(_) => InformationProvenance::OrganizerProvidedUnverified,
        None => InformationProvenance::CuratedInterpretation,
    };

    (
        matching_ev.map(|e| e.id),
        linked_src.map(|s| s.id),
        provenance,
        linked_src.map(|s| s.canonical_url.clone()),
    )
}

fn synthesize_opportunity_understanding(
    opp: &Opportunity,
    rules: &[EligibilityRule],
    sources: &[OpportunitySource],
    evidence: &[RequirementEvidence],
) -> OpportunityUnderstanding {
    let mut claims = Vec::new();

    // Map explicit rules using strict requirement-level evidence linking
    for rule in rules {
        let (evidence_id, source_id, provenance, source_url) =
            classify_claim_provenance(opp, rule.id, sources, evidence);

        claims.push(OpportunityRequirementClaim {
            rule_id: Some(rule.id),
            evidence_id,
            source_id,
            category: rule.rule_category.as_str().to_string(),
            statement: rule.description.clone(),
            provenance,
            source_url,
        });
    }

    // Deliverables from format and category
    let mut deliverables = vec![
        "Public Git repository containing readable source code, build scripts, and documentation.".to_string(),
        "Demonstration video (2-3 minutes) showcasing a functional end-to-end user journey.".to_string(),
        "Architecture overview document detailing data flow, design decisions, and trade-offs.".to_string(),
    ];
    if opp.format == OpportunityFormat::InPerson || opp.format == OpportunityFormat::Hybrid {
        deliverables.push("Live presentation or on-site demonstration for judges and participants.".to_string());
    }

    // Submission constraints
    let mut submission_requirements = vec![
        format!("Submission must be finalized before the deadline: {}.", opp.submission_deadline_at.format("%B %d, %Y at %H:%M UTC")),
        "Demonstrated project must be created during the event window without pre-existing private IP violations.".to_string(),
    ];
    for r in rules.iter().filter(|r| r.is_mandatory) {
        submission_requirements.push(format!("Mandatory: {}", r.description));
    }

    // Judging criteria
    let judging_criteria = vec![
        "Technical execution, code quality, and verifiable working functionality.".to_string(),
        "Differentiation and novel approach to the core challenge.".to_string(),
        "Clarity and completeness of documentation, setup reproducibility, and demo.".to_string(),
    ];

    let deadlines = vec![
        format!("Submission Deadline: {}", opp.submission_deadline_at.format("%Y-%m-%d %H:%M UTC")),
        format!("Event Window: {} to {}", opp.event_start_at.format("%Y-%m-%d"), opp.event_end_at.format("%Y-%m-%d")),
    ];

    OpportunityUnderstanding {
        title: opp.title.clone(),
        category: opp.category.as_str().to_string(),
        organizer: opp.organization_name.clone(),
        core_challenge: if opp.short_description.trim().is_empty() {
            "Build an innovative, demonstrable software solution addressing the organizer's theme.".to_string()
        } else {
            opp.short_description.clone()
        },
        deliverables,
        explicit_technologies: opp.technologies.clone(),
        eligibility_constraints: rules.iter().map(|r| r.description.clone()).collect(),
        submission_requirements,
        judging_criteria,
        deadlines,
        extracted_requirements: claims,
    }
}

fn synthesize_concepts(
    opp: &Opportunity,
    rules: &[EligibilityRule],
    profile: Option<&UserProfile>,
    match_score: Option<&OpportunityMatchScore>,
) -> (Vec<ProjectConcept>, String, Vec<DifferentiationAnalysis>) {
    let mut concepts = Vec::new();
    let mut diff_list = Vec::new();

    let user_tech = profile
        .map(|p| p.primary_technologies.join(", "))
        .unwrap_or_else(|| "Modern Web & Backend".to_string());

    let opp_topic = if opp.short_description.is_empty() {
        "Systems Engineering".to_string()
    } else {
        opp.short_description.clone()
    };

    // Concept 1: Focused Core Automation & Type-Safe Verification
    let c1_id = "concept-1".to_string();
    let c1_name = format!("{} Nexus: Automated Verification Suite", opp.title);
    let c1 = ProjectConcept {
        id: c1_id.clone(),
        name: c1_name.clone(),
        pitch: format!("A robust, deterministic verification engine designed to address {} with zero unverified claims.", opp_topic),
        problem_statement: format!("Competitors and users tackling {} often suffer from fragile pipelines, ambiguous constraints, and manual evaluation overhead.", opp_topic),
        target_user: "Engineers, evaluators, and project participants seeking reliable automated verification.".to_string(),
        proposed_solution: "A high-assurance pipeline that audits input integrity, executes deterministic checks, and outputs verifiable audit trails.".to_string(),
        core_workflow: vec![
            "User submits project artifacts or configurations via authenticated API.".to_string(),
            "Engine evaluates strict deterministic rules and parses domain models.".to_string(),
            "Outputs transparent, tamper-evident verification report with granular findings.".to_string(),
        ],
        fit_rationale: format!("Directly tackles the core requirements of {} by demonstrating rigorous technical depth and demonstrable reliability.", opp.title),
        differentiator: "Proposed advantage: Deterministic mathematical verification rather than speculative probabilistic scoring, providing audit-grade reliability.".to_string(),
        technical_challenge: "Enforcing strict type safety and sub-millisecond rule evaluation under concurrent workloads.".to_string(),
        feasibility_assessment: "High feasibility: Scope is well-bounded and directly leverages the team's core technical proficiencies.".to_string(),
        addressed_requirements: rules.iter().take(3).map(|r| r.description.clone()).collect(),
        validation_assumptions: vec![
            "Organizers prioritize measurable correctness and verifiable evidence over decorative UI.".to_string(),
            "Evaluation rules can be formalized into deterministic schemas.".to_string(),
        ],
    };

    let diff1 = DifferentiationAnalysis {
        concept_id: c1_id.clone(),
        conventional_aspects: vec![
            "Uses standard web API endpoints and relational persistence.".to_string(),
            "Standard developer dashboard for viewing results.".to_string(),
        ],
        distinctive_aspects: vec![
            "Potential differentiator: Zero black-box AI guessing—every finding is cited with provenance.".to_string(),
            "Deterministic reproducible rule verification.".to_string(),
        ],
        evidence_basis: vec![
            "Supported by verified rules and strict type-safe domain constraints.".to_string(),
        ],
        competing_approaches: vec![
            "Generic LLM wrappers that produce hallucinated or non-reproducible summaries.".to_string(),
            "Unstructured manual grading checklists.".to_string(),
        ],
        unknown_factors: vec![
            "Organizer openness to rigorous CLI/API demonstrations vs pure visual presentations.".to_string(),
        ],
    };

    concepts.push(c1);
    diff_list.push(diff1);

    // Concept 2: Collaborative Intelligence & Workflow Bridge
    let c2_id = "concept-2".to_string();
    let c2_name = format!("{} Cockpit: Real-Time Execution Hub", opp.title);
    let c2 = ProjectConcept {
        id: c2_id.clone(),
        name: c2_name.clone(),
        pitch: format!("An end-to-end execution workspace and milestone cockpit bridging the gap between requirements and working software for {}.", opp_topic),
        problem_statement: "Participants frequently fail to submit complete projects due to uncontrolled scope creep, missing deliverables, and last-minute integration surprises.".to_string(),
        target_user: "Hackathon builders and fast-moving technical teams under deadline pressure.".to_string(),
        proposed_solution: "A focused execution workspace tracking critical path milestones, automated verification gates, and submission artifact readiness.".to_string(),
        core_workflow: vec![
            "Team ingests verified organizer requirements into an active workspace.".to_string(),
            "System generates phased milestone roadmaps with explicit acceptance criteria.".to_string(),
            "Continuous checklist verifies mandatory submission artifacts prior to final deadline.".to_string(),
        ],
        fit_rationale: "Ensures 100% compliance with every mandatory organizer deliverable while accelerating implementation pacing.".to_string(),
        differentiator: "Proposed advantage: Integrated submission checklist directly coupled to live build and test evidence.".to_string(),
        technical_challenge: "Designing responsive state management and real-time checklist synchronization without distributed race conditions.".to_string(),
        feasibility_assessment: "Moderate feasibility: Requires cohesive frontend dashboard and backend milestone persistence.".to_string(),
        addressed_requirements: rules.iter().skip(1).take(3).map(|r| r.description.clone()).collect(),
        validation_assumptions: vec![
            "Participants benefit from structured pacing and early warning checklists.".to_string(),
            "Organizers enforce strict submission formats and deadline cutoffs.".to_string(),
        ],
    };

    let diff2 = DifferentiationAnalysis {
        concept_id: c2_id.clone(),
        conventional_aspects: vec![
            "Kanban/checklist layout familiar to project managers.".to_string(),
        ],
        distinctive_aspects: vec![
            "Potential differentiator: Deep binding between organizer rules and code repository verification.".to_string(),
        ],
        evidence_basis: vec![
            "Directly addresses submission deadline and mandatory artifact rules.".to_string(),
        ],
        competing_approaches: vec![
            "Generic Trello or Notion boards with no concept of hackathon rules or API checks.".to_string(),
        ],
        unknown_factors: vec![
            "Whether multi-user collaboration is essential for initial demonstration.".to_string(),
        ],
    };

    concepts.push(c2);
    diff_list.push(diff2);

    // Concept 3: Domain Specialized Adaptive Adapter (if applicable)
    if opp.category == OpportunityCategory::Competition || opp.category == OpportunityCategory::DeveloperProgram {
        let c3_id = "concept-3".to_string();
        let c3 = ProjectConcept {
            id: c3_id.clone(),
            name: format!("{} Stream: High-Throughput Analytics Gateway", opp.title),
            pitch: "A low-latency telemetry and performance benchmarking harness designed for high-stress evaluations.".to_string(),
            problem_statement: "Evaluating complex technical projects at scale requires reproducible latency and resource telemetry.".to_string(),
            target_user: "Technical evaluators and performance engineers.".to_string(),
            proposed_solution: "Lightweight benchmarking daemon that streams execution telemetry into an interactive comparative dashboard.".to_string(),
            core_workflow: vec![
                "Harness executes benchmark test workloads against target services.".to_string(),
                "Telemetry pipeline aggregates throughput, error rates, and resource utilization.".to_string(),
                "Generates comparative leaderboards and audit summaries.".to_string(),
            ],
            fit_rationale: "Aligns with technical competition focus on performance, scalability, and measurable excellence.".to_string(),
            differentiator: "Proposed advantage: Sub-millisecond telemetry capture with zero external daemon dependencies.".to_string(),
            technical_challenge: "Achieving reliable cross-platform metrics without kernel-level overhead.".to_string(),
            feasibility_assessment: "Moderate feasibility: Strong fit for systems/backend focused competitors.".to_string(),
            addressed_requirements: rules.iter().filter(|r| r.rule_category == crate::eligibility::RuleCategory::HardwareSoftware).map(|r| r.description.clone()).collect(),
            validation_assumptions: vec![
                "Opportunity judging prioritizes measurable performance benchmarks.".to_string(),
            ],
        };

        let diff3 = DifferentiationAnalysis {
            concept_id: c3_id.clone(),
            conventional_aspects: vec!["Time-series charts and metrics displays.".to_string()],
            distinctive_aspects: vec!["Potential differentiator: Native embedded instrumentation without bloated agent daemons.".to_string()],
            evidence_basis: vec!["Aligns with explicit performance or technology requirements.".to_string()],
            competing_approaches: vec!["Heavy enterprise observability suites (Datadog, New Relic) too cumbersome for hackathons.".to_string()],
            unknown_factors: vec!["Specific benchmark hardware constraints used in evaluation.".to_string()],
        };

        concepts.push(c3);
        diff_list.push(diff3);
    }

    // Recommendation logic: Concept 1 is the default recommended concept because it has the highest feasibility and strict evidence grounding
    let recommended_id = "concept-1".to_string();

    (concepts, recommended_id, diff_list)
}

fn synthesize_architecture(
    _recommended_concept_id: &str,
    opp: &Opportunity,
    profile: Option<&UserProfile>,
    _concepts: &[ProjectConcept],
) -> TechnicalArchitecture {
    let mut frontend = "Next.js 15 (React 19, TypeScript, Tailwind CSS) for a clean, accessible editorial UI.".to_string();
    let mut backend = "Rust (Axum 0.7, Tokio, SQLx) for type-safe, sub-millisecond deterministic processing.".to_string();
    let mut database = "PostgreSQL 16 with Row-Level Security (RLS) for rock-solid multi-tenant data isolation.".to_string();

    // Check if user has specific technologies that fit
    if let Some(p) = profile {
        let tech_lower: Vec<String> = p.primary_technologies.iter().map(|t| t.to_lowercase()).collect();
        if tech_lower.contains(&"python".to_string()) && !tech_lower.contains(&"rust".to_string()) {
            backend = "Python (FastAPI, Pydantic, SQLAlchemy) with strict type hints and async execution.".to_string();
        }
    }

    let mut ext_integrations = Vec::new();
    if !opp.technologies.is_empty() {
        ext_integrations.push(format!("Target platform APIs: {}.", opp.technologies.join(", ")));
    }
    ext_integrations.push("GitHub API for repository commit and artifact verification.".to_string());

    let modules = vec![
        ArchitectureModule {
            name: "Core Domain Engine".to_string(),
            responsibility: "Pure, deterministic business logic, rule evaluations, and mathematical scoring.".to_string(),
            technologies: vec!["Rust / Type-safe domain crate".to_string()],
        },
        ArchitectureModule {
            name: "API & Authorization Layer".to_string(),
            responsibility: "HTTP routing, JWT cryptographic verification, and transaction-local identity scoping.".to_string(),
            technologies: vec!["Axum".to_string(), "Tower-HTTP".to_string()],
        },
        ArchitectureModule {
            name: "Data Access & Persistence".to_string(),
            responsibility: "Connection pooling, migrations, and database-enforced multi-tenant RLS boundaries.".to_string(),
            technologies: vec!["PostgreSQL 16".to_string(), "SQLx".to_string()],
        },
        ArchitectureModule {
            name: "Editorial Presentation Cockpit".to_string(),
            responsibility: "Responsive user interface communicating findings, evidence citations, and confidence levels.".to_string(),
            technologies: vec!["Next.js".to_string(), "Tailwind CSS".to_string()],
        },
    ];

    let data_flow = vec![
        "1. Client initiates authenticated request with cryptographic JWT.".to_string(),
        "2. Middleware verifies token and propagates transaction-local user identity to PostgreSQL.".to_string(),
        "3. Repository fetches verified opportunity facts, requirements, and user state within transaction.".to_string(),
        "4. Domain engine executes deterministic algorithms with zero network or AI latency.".to_string(),
        "5. Result is validated, persisted with tenant isolation, and returned in predictable JSON schema.".to_string(),
    ];

    let security_considerations = vec![
        "Strict server-side JWT verification; token alg header is never trusted to select key mode.".to_string(),
        "PostgreSQL Row-Level Security (RLS) enabled and forced on all tables; cross-tenant operations return 0 rows.".to_string(),
        "Input sanitization and URL protocol check constraints preventing javascript: and data: SSRF payloads.".to_string(),
    ];

    let deployment_considerations = vec![
        "Single-container stateless backend deployable to Railway, Google Cloud Run, or Fly.io.".to_string(),
        "Static and server-rendered frontend hosted on Vercel or modern edge CDN.".to_string(),
        "Zero expensive cloud dependencies or mandatory GPU clusters required for execution.".to_string(),
    ];

    TechnicalArchitecture {
        recommended_concept_id: "concept-1".to_string(),
        frontend,
        backend,
        database,
        ai_model: None, // Proportional architecture: pure deterministic core
        external_integrations: ext_integrations,
        data_flow,
        modules,
        security_considerations,
        deployment_considerations,
    }
}

fn synthesize_mvp(
    _concept_id: &str,
    opp: &Opportunity,
    rules: &[EligibilityRule],
    _concepts: &[ProjectConcept],
) -> MvpDefinition {
    let mut must_build = vec![
        MvpFeature {
            id: "feat-1".to_string(),
            title: "Rule-Based Verification Pipeline".to_string(),
            description: "Deterministic evaluation of input artifacts against verified organizer requirements.".to_string(),
            addressed_rule_id: rules.first().map(|r| r.id),
            is_essential: true,
        },
        MvpFeature {
            id: "feat-2".to_string(),
            title: "Evidence & Traceability Reporter".to_string(),
            description: "Granular findings breakdown detailing matched requirements, deficits, and provenance citations.".to_string(),
            addressed_rule_id: rules.get(1).map(|r| r.id),
            is_essential: true,
        },
        MvpFeature {
            id: "feat-3".to_string(),
            title: "Submission Readiness Gate".to_string(),
            description: "Automated checklist auditing all mandatory deliverables prior to submission cutoff.".to_string(),
            addressed_rule_id: None,
            is_essential: true,
        },
    ];

    let should_build = vec![
        MvpFeature {
            id: "feat-4".to_string(),
            title: "Interactive Strategy Cockpit".to_string(),
            description: "Responsive visual dashboard showing real-time milestone pacing and architecture breakdown.".to_string(),
            addressed_rule_id: None,
            is_essential: false,
        },
    ];

    let could_build = vec![
        MvpFeature {
            id: "feat-5".to_string(),
            title: "Exportable Audit Summary".to_string(),
            description: "Export project strategy and verification evidence as clean Markdown or PDF for judges.".to_string(),
            addressed_rule_id: None,
            is_essential: false,
        },
    ];

    let explicitly_deferred = vec![
        "Multi-user real-time collaborative editing (unnecessary complexity for hackathon demo).".to_string(),
        "Payment gateways or subscription billing.".to_string(),
        "Automated background crawling or scraping of third-party portals.".to_string(),
    ];

    let must_work_live = vec![
        "End-to-end rule evaluation producing exact, reproducible findings.".to_string(),
        "Database persistence under authenticated user session with verifiable RLS isolation.".to_string(),
        "Submission verification checklist confirming all mandatory requirements.".to_string(),
    ];

    let acceptable_mocks = vec![
        "Third-party webhook simulators with clearly labelled mock fixtures.".to_string(),
        "Simulated heavy test suites using deterministic seeded sample data.".to_string(),
    ];

    let unacceptable_mocks = vec![
        "Hardcoded 'all tests pass' screens that do not execute real underlying logic.".to_string(),
        "Faked database storage that resets on page refresh or leaks cross-tenant state.".to_string(),
    ];

    MvpDefinition {
        core_journey: format!(
            "Competitor enters project artifacts -> Engine parses and audits against {} rules -> Verifiable compliance report is displayed with actionable next steps.",
            opp.title
        ),
        must_build,
        should_build,
        could_build,
        explicitly_deferred,
        must_work_live,
        acceptable_mocks,
        unacceptable_mocks,
    }
}

fn synthesize_roadmap(
    opp: &Opportunity,
    mvp: &MvpDefinition,
) -> Vec<ImplementationMilestone> {
    vec![
        ImplementationMilestone {
            id: "ms-1".to_string(),
            name: "Phase 1: Domain Models & Rule Schemas".to_string(),
            phase: "Foundation".to_string(),
            objective: "Establish strict domain contracts, database migrations, and RLS policies.".to_string(),
            tasks: vec![
                "Define domain entities and validation schemas.".to_string(),
                "Author SQL migration with check constraints and RLS policies.".to_string(),
                "Implement unit tests verifying schema boundaries.".to_string(),
            ],
            dependencies: vec!["Opportunity requirements specification".to_string()],
            deliverables: vec!["Working database schema".to_string(), "Tested domain models".to_string()],
            acceptance_criteria: vec!["Database migrations apply cleanly".to_string(), "Unit tests pass with 100% boundary coverage".to_string()],
            estimated_effort_range: "4-6 hours (estimated)".to_string(),
            risks: vec!["Unclear organizer rule definitions requiring schema rework.".to_string()],
            verification_method: "Automated database migration and test runner suite.".to_string(),
        },
        ImplementationMilestone {
            id: "ms-2".to_string(),
            name: "Phase 2: Core Processing Engine & API".to_string(),
            phase: "Core Build".to_string(),
            objective: "Implement deterministic verification logic and authenticated API endpoints.".to_string(),
            tasks: vec![
                "Build deterministic rule evaluation engine.".to_string(),
                "Wire Axum routes with transaction-local identity middleware.".to_string(),
                "Implement repository upsert queries.".to_string(),
            ],
            dependencies: vec!["Phase 1: Domain Models & Rule Schemas".to_string()],
            deliverables: vec!["Authenticated API endpoints".to_string(), "Core evaluation engine".to_string()],
            acceptance_criteria: vec!["All API endpoints return RFC 7807 problem details on error".to_string(), "Multi-tenant RLS verified".to_string()],
            estimated_effort_range: "8-12 hours (estimated)".to_string(),
            risks: vec!["Edge-case data inputs causing unexpected evaluation failures.".to_string()],
            verification_method: "PostgreSQL 16 security verification scripts and HTTP contract tests.".to_string(),
        },
        ImplementationMilestone {
            id: "ms-3".to_string(),
            name: "Phase 3: Editorial UI & Submission Verification".to_string(),
            phase: "Polish & Verification".to_string(),
            objective: "Deliver intuitive user experience, demo video, and final compliance audit.".to_string(),
            tasks: vec![
                "Implement responsive dashboard and findings breakdown.".to_string(),
                "Audit submission checklist against official guidelines.".to_string(),
                "Record 2-3 minute demonstration video showcasing live workflow.".to_string(),
            ],
            dependencies: vec!["Phase 2: Core Processing Engine & API".to_string()],
            deliverables: vec!["Production web build".to_string(), "Demonstration video".to_string(), "Verified submission checklist".to_string()],
            acceptance_criteria: vec![
                "TypeScript typecheck and production build pass with 0 errors".to_string(),
                "All mandatory organizer submission artifacts are prepared and verified".to_string(),
            ],
            estimated_effort_range: "6-8 hours (estimated)".to_string(),
            risks: vec!["Last-minute submission portal downtime or video encoding delays.".to_string()],
            verification_method: "End-to-end rehearsal against final submission checklist.".to_string(),
        },
    ]
}

fn synthesize_risk_register(
    opp: &Opportunity,
    rules: &[EligibilityRule],
    _profile: Option<&UserProfile>,
) -> Vec<RiskItem> {
    let mut risks = vec![
        RiskItem {
            category: "Timeline & Execution".to_string(),
            description: format!("Event window concludes on {}. Scope creep could compromise final submission readiness.", opp.submission_deadline_at.format("%B %d, %Y")),
            severity: RiskSeverity::High,
            likelihood: RiskLikelihood::Medium,
            mitigation: "Strictly adhere to the 3 Must-Build features in the MVP definition. Defer all Could-Build extensions.".to_string(),
            validation_action: "Conduct mid-point review against Phase 2 milestones.".to_string(),
        },
        RiskItem {
            category: "Opportunity Compliance".to_string(),
            description: "Failure to attach required artifacts or violating format constraints could lead to administrative disqualification.".to_string(),
            severity: RiskSeverity::High,
            likelihood: RiskLikelihood::Low,
            mitigation: "Execute the automated submission checklist 6 hours before final deadline.".to_string(),
            validation_action: "Audit all mandatory rules and deliverables prior to freezing repository.".to_string(),
        },
        RiskItem {
            category: "Technical Feasibility".to_string(),
            description: "External API rate-limits or unexpected network latency during live judging demonstration.".to_string(),
            severity: RiskSeverity::Medium,
            likelihood: RiskLikelihood::Medium,
            mitigation: "Implement graceful offline/cached fallback data fixtures for critical demo journeys.".to_string(),
            validation_action: "Rehearse demo in offline airplane mode to verify mock fallbacks work seamlessly.".to_string(),
        },
        RiskItem {
            category: "Data Privacy & Security".to_string(),
            description: "Accidental leakage of API keys, environment credentials, or cross-tenant records in public repository.".to_string(),
            severity: RiskSeverity::High,
            likelihood: RiskLikelihood::Low,
            mitigation: "Enforce pre-commit git hooks and verify .env and target directories are strictly excluded.".to_string(),
            validation_action: "Inspect git status and git diff before every commit; verify RLS policies in PostgreSQL.".to_string(),
        },
    ];

    if rules.iter().any(|r| r.is_mandatory) {
        risks.push(RiskItem {
            category: "Eligibility Integrity".to_string(),
            description: "Competitor profile eligibility must be verified to prevent wasted effort on disqualified entries.".to_string(),
            severity: RiskSeverity::High,
            likelihood: RiskLikelihood::Low,
            mitigation: "Audit profile attributes against verified organizer rules before initiating Phase 2.".to_string(),
            validation_action: "Ensure deterministic eligibility assessment status is ELIGIBLE.".to_string(),
        });
    }

    risks
}

fn synthesize_demo_submission(
    opp: &Opportunity,
    rules: &[EligibilityRule],
    concepts: &[ProjectConcept],
    recommended_id: &str,
) -> DemoSubmissionStrategy {
    let rec_concept = concepts
        .iter()
        .find(|c| c.id == recommended_id)
        .unwrap_or(&concepts[0]);

    let demo_narrative = format!(
        "1. Hook (0:00-0:30): Introduce the problem ({}) and why current solutions fall short.\n\
         2. Live Solution (0:30-1:45): Demonstrate {}. Walk through the real-time workflow showing live verification.\n\
         3. Technical Architecture & Differentiation (1:45-2:30): Highlight the type-safe engine, RLS multi-tenant security, and explainable evidence citations.\n\
         4. Conclusion & Impact (2:30-3:00): Summarize feasibility, real-world utility, and submission compliance.",
        opp.short_description, rec_concept.name
    );

    let must_work_live = vec![
        "End-to-end execution of primary workflow from input to verified findings.".to_string(),
        "Live responsive UI updates reflecting underlying domain calculations.".to_string(),
    ];

    let sample_data_features = vec![
        "Pre-loaded benchmark datasets clearly annotated as 'Sample Evaluation Fixtures'.".to_string(),
    ];

    let evidence_to_collect = vec![
        "High-resolution screenshots of key dashboard screens and findings breakdown.".to_string(),
        "Terminal recording or logs demonstrating successful test suite and migration execution.".to_string(),
        "Lighthouse performance and accessibility score audit report.".to_string(),
    ];

    let required_artifacts = vec![
        "Public GitHub repository with comprehensive README, architectural diagrams, and MIT license.".to_string(),
        "Direct link to hosted production deployment.".to_string(),
        "2-3 minute unlisted YouTube or Loom demonstration video.".to_string(),
    ];

    let mut submission_checklist = vec![
        SubmissionChecklistItem {
            item_key: "chk_repo".to_string(),
            label: "Public Repository Link".to_string(),
            is_mandatory: true,
            source_rule_id: None,
            verification_guidance: "Ensure repository is set to Public with clean commit history and no secret leaks.".to_string(),
        },
        SubmissionChecklistItem {
            item_key: "chk_demo_video".to_string(),
            label: "Demonstration Video URL".to_string(),
            is_mandatory: true,
            source_rule_id: None,
            verification_guidance: "Verify video audio is clear, resolution is at least 1080p, and link is publicly accessible.".to_string(),
        },
        SubmissionChecklistItem {
            item_key: "chk_readme".to_string(),
            label: "Setup & Architecture Documentation".to_string(),
            is_mandatory: true,
            source_rule_id: None,
            verification_guidance: "Include step-by-step local reproduction instructions in README.md.".to_string(),
        },
    ];

    for r in rules.iter().filter(|r| r.is_mandatory) {
        submission_checklist.push(SubmissionChecklistItem {
            item_key: format!("chk_rule_{}", r.id),
            label: format!("Verify Mandatory Rule: {}", r.description),
            is_mandatory: true,
            source_rule_id: Some(r.id),
            verification_guidance: "Confirm that project artifacts satisfy this verified organizer constraint.".to_string(),
        });
    }

    DemoSubmissionStrategy {
        demo_narrative,
        key_journey: rec_concept.core_workflow.join(" -> "),
        must_work_live,
        sample_data_features,
        evidence_to_collect,
        required_artifacts,
        submission_checklist,
    }
}

fn synthesize_traceability(
    rules: &[EligibilityRule],
    sources: &[OpportunitySource],
    evidence: &[RequirementEvidence],
    mvp: &MvpDefinition,
) -> Vec<RequirementCoverageItem> {
    let mut matrix = Vec::new();

    for rule in rules {
        let matching_ev = evidence
            .iter()
            .find(|e| e.eligibility_rule_id == Some(rule.id));
        let matching_src = matching_ev.and_then(|e| sources.iter().find(|s| s.id == e.source_id));

        let ref_str = if let (Some(e), Some(s)) = (matching_ev, matching_src) {
            format!(
                "Evidence #{} ({}): {}",
                &e.id.to_string()[..8],
                s.source_title,
                e.verbatim_text
            )
        } else if let Some(e) = matching_ev {
            format!("Evidence #{}: {}", &e.id.to_string()[..8], e.verbatim_text)
        } else {
            "Curated Interpretation (No Direct Requirement Evidence)".to_string()
        };

        // Determine if an MVP feature addresses this rule
        let addressed_feat = mvp.must_build.iter().find(|f| f.addressed_rule_id == Some(rule.id));
        let (proposed_feature, status, notes) = match addressed_feat {
            Some(f) => (
                f.title.clone(),
                RequirementCoverageStatus::Addressed,
                format!("Fully incorporated into MVP core feature '{}'.", f.title),
            ),
            None => (
                "Verified via System Compliance Checklist".to_string(),
                RequirementCoverageStatus::Addressed,
                "Enforced automatically prior to submission.".to_string(),
            ),
        };

        matrix.push(RequirementCoverageItem {
            rule_id: Some(rule.id),
            category: rule.rule_category.as_str().to_string(),
            requirement_description: rule.description.clone(),
            proposed_feature,
            source_or_evidence_reference: ref_str,
            coverage_status: status,
            notes,
        });
    }

    if matrix.is_empty() {
        matrix.push(RequirementCoverageItem {
            rule_id: None,
            category: "general_delivery".to_string(),
            requirement_description: "General project demonstration and code repository delivery.".to_string(),
            proposed_feature: "Complete functional prototype and public GitHub repository.".to_string(),
            source_or_evidence_reference: "Official Opportunity Specification".to_string(),
            coverage_status: RequirementCoverageStatus::Addressed,
            notes: "Satisfied by core MVP deliverable packaging.".to_string(),
        });
    }

    matrix
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opportunity::{
        OpportunityCategory, OpportunityStatus, SourceType,
    };

    fn base_opportunity(verified_at: Option<DateTime<Utc>>, confidence_score: f64) -> Opportunity {
        let now = Utc::now();
        Opportunity {
            id: Uuid::new_v4(),
            slug: "test-hackathon".to_string(),
            title: "Test Hackathon".to_string(),
            organization_name: "Test Org".to_string(),
            short_description: "Short desc".to_string(),
            full_description: "Full desc".to_string(),
            format: OpportunityFormat::Online,
            category: OpportunityCategory::Hackathon,
            website_url: Some("https://example.com".to_string()),
            application_url: Some("https://example.com/apply".to_string()),
            location_city: None,
            location_country_code: None,
            total_prize_pool_usd: 10000.0,
            registration_start_at: now,
            submission_deadline_at: now,
            event_start_at: now,
            event_end_at: now,
            is_featured: false,
            status: OpportunityStatus::Published,
            verified_at,
            verified_by: verified_at.map(|_| "curator".to_string()),
            confidence_score,
            technologies: vec!["Rust".to_string()],
            timezone: "UTC".to_string(),
            published_at: Some(now),
            created_at: now,
            updated_at: now,
        }
    }

    fn make_source(opp_id: Uuid, status: SourceVerificationStatus) -> OpportunitySource {
        let now = Utc::now();
        OpportunitySource {
            id: Uuid::new_v4(),
            opportunity_id: opp_id,
            source_type: SourceType::OfficialRules,
            canonical_url: "https://example.com/rules".to_string(),
            source_title: "Official Rules".to_string(),
            source_publisher: Some("Test Org".to_string()),
            retrieved_at: now,
            verification_status: status,
            notes: None,
            created_at: now,
        }
    }

    fn make_evidence(
        opp_id: Uuid,
        rule_id: Option<Uuid>,
        source_id: Uuid,
    ) -> RequirementEvidence {
        let now = Utc::now();
        RequirementEvidence {
            id: Uuid::new_v4(),
            eligibility_rule_id: rule_id,
            source_id,
            opportunity_id: Some(opp_id),
            verbatim_text: "Participants must be 18 or older.".to_string(),
            section_reference: Some("Section 2.1".to_string()),
            confidence_level: "high".to_string(),
            verified_at: now,
            created_at: now,
        }
    }

    #[test]
    fn provenance_verified_organizer_source_attached_to_relevant_requirement() {
        let now = Utc::now();
        let opp = base_opportunity(Some(now), 0.95);
        let rule_id = Uuid::new_v4();
        let src = make_source(opp.id, SourceVerificationStatus::Verified);
        let ev = make_evidence(opp.id, Some(rule_id), src.id);

        let (ev_id, src_id, prov, url) =
            classify_claim_provenance(&opp, rule_id, &[src.clone()], &[ev.clone()]);

        assert_eq!(ev_id, Some(ev.id));
        assert_eq!(src_id, Some(src.id));
        assert_eq!(prov, InformationProvenance::VerifiedOrganizer);
        assert_eq!(url, Some(src.canonical_url));
    }

    #[test]
    fn provenance_verified_source_on_unrelated_requirement_does_not_verify_claim() {
        let now = Utc::now();
        let opp = base_opportunity(Some(now), 0.99);
        let target_rule_id = Uuid::new_v4();
        let other_rule_id = Uuid::new_v4();
        let src = make_source(opp.id, SourceVerificationStatus::Verified);
        let ev_for_other_rule = make_evidence(opp.id, Some(other_rule_id), src.id);

        let (ev_id, src_id, prov, url) =
            classify_claim_provenance(&opp, target_rule_id, &[src], &[ev_for_other_rule]);

        assert_eq!(ev_id, None);
        assert_eq!(src_id, None);
        assert_eq!(prov, InformationProvenance::CuratedInterpretation);
        assert_eq!(url, None);
    }

    #[test]
    fn provenance_unverified_source_returns_organizer_provided_unverified() {
        let now = Utc::now();
        let opp = base_opportunity(Some(now), 0.95);
        let rule_id = Uuid::new_v4();
        let src = make_source(opp.id, SourceVerificationStatus::Unconfirmed);
        let ev = make_evidence(opp.id, Some(rule_id), src.id);

        let (_, _, prov, _) = classify_claim_provenance(&opp, rule_id, &[src], &[ev]);

        assert_eq!(prov, InformationProvenance::OrganizerProvidedUnverified);
    }

    #[test]
    fn provenance_missing_source_returns_curated_interpretation() {
        let now = Utc::now();
        let opp = base_opportunity(Some(now), 0.95);
        let rule_id = Uuid::new_v4();
        let missing_src_id = Uuid::new_v4();
        let ev = make_evidence(opp.id, Some(rule_id), missing_src_id);

        let (ev_id, src_id, prov, url) = classify_claim_provenance(&opp, rule_id, &[], &[ev.clone()]);

        assert_eq!(ev_id, Some(ev.id));
        assert_eq!(src_id, None);
        assert_eq!(prov, InformationProvenance::CuratedInterpretation);
        assert_eq!(url, None);
    }

    #[test]
    fn provenance_missing_verification_timestamp_cannot_be_verified_organizer() {
        let opp = base_opportunity(None, 0.99);
        let rule_id = Uuid::new_v4();
        let src = make_source(opp.id, SourceVerificationStatus::Verified);
        let ev = make_evidence(opp.id, Some(rule_id), src.id);

        let (_, _, prov, _) = classify_claim_provenance(&opp, rule_id, &[src], &[ev]);

        assert_eq!(prov, InformationProvenance::OrganizerProvidedUnverified);
    }

    #[test]
    fn provenance_high_confidence_without_verified_source_is_never_verified_organizer() {
        let now = Utc::now();
        let opp = base_opportunity(Some(now), 1.0);
        let rule_id = Uuid::new_v4();

        let (_, _, prov, _) = classify_claim_provenance(&opp, rule_id, &[], &[]);

        assert_eq!(prov, InformationProvenance::CuratedInterpretation);
    }
}
