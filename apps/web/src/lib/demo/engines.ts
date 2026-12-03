import type {
  AssessmentStatus,
  EligibilityAssessment,
  EvidenceEvaluationStatus,
  ExperienceLevel,
  FactorScoreBreakdown,
  MatchConfidence,
  MatchEligibilityContext,
  OpportunityMatchScore,
  OpportunityStrategy,
  RequirementCoverageItem,
  RequirementFinding,
  RequirementOutcome,
  RuleEvidenceFinding,
  UserProfile,
} from "../api";
import { DEMO_USER_ID } from "./config";
import type { DemoEligibilityRuleSpec, DemoOpportunityRecord } from "./dataset";

const MAX_EVIDENCE_AGE_DAYS = 180;

const EXPERIENCE_RANK: Record<ExperienceLevel, number> = {
  beginner: 1,
  intermediate: 2,
  advanced: 3,
  expert: 4,
};

function calculateAgeYears(birthDateIso: string, now: Date): number | null {
  const parsed = new Date(`${birthDateIso}T00:00:00Z`);
  if (Number.isNaN(parsed.getTime())) return null;
  let age = now.getUTCFullYear() - parsed.getUTCFullYear();
  const mDiff = now.getUTCMonth() - parsed.getUTCMonth();
  if (mDiff < 0 || (mDiff === 0 && now.getUTCDate() < parsed.getUTCDate())) {
    age -= 1;
  }
  return age;
}

export function auditEvidenceItem(
  ev: RuleEvidenceFinding,
  now: Date
): EvidenceEvaluationStatus | null {
  if (!ev.source_url || ev.source_url.trim().length === 0) {
    return "INVALID_SOURCE";
  }
  if (ev.source_verification_status === "rejected") {
    return "INVALID_SOURCE";
  }
  const conf = ev.confidence_level.trim().toLowerCase();
  if (conf === "low" || conf === "unconfirmed") {
    return "LOW_CONFIDENCE";
  }
  const verifiedAt = new Date(ev.verified_at);
  if (Number.isNaN(verifiedAt.getTime())) {
    return "STALE_EVIDENCE";
  }
  const ageDays = Math.floor(
    (now.getTime() - verifiedAt.getTime()) / (1000 * 60 * 60 * 24)
  );
  if (ageDays < 0 || ageDays > MAX_EVIDENCE_AGE_DAYS) {
    return "STALE_EVIDENCE";
  }
  return null;
}

export function evaluateEvidenceSet(
  evidence: RuleEvidenceFinding[],
  now: Date,
  contradictory = false
): { status: EvidenceEvaluationStatus; issueReason: string | null } {
  if (contradictory && evidence && evidence.length > 1) {
    return {
      status: "CONTRADICTORY_EVIDENCE",
      issueReason:
        "Multiple evidence citations for this requirement contain conflicting statements.",
    };
  }
  if (!evidence || evidence.length === 0) {
    return {
      status: "MISSING_EVIDENCE",
      issueReason: "No primary evidence citation is attached to this requirement.",
    };
  }

  let firstIssue: EvidenceEvaluationStatus | null = null;
  for (const ev of evidence) {
    const issue = auditEvidenceItem(ev, now);
    if (issue === null) {
      return { status: "VERIFIED_FRESH", issueReason: null };
    }
    if (firstIssue === null) {
      firstIssue = issue;
    }
  }

  switch (firstIssue) {
    case "STALE_EVIDENCE":
      return {
        status: "STALE_EVIDENCE",
        issueReason:
          "Attached evidence is stale (older than the 180-day freshness policy limit).",
      };
    case "LOW_CONFIDENCE":
      return {
        status: "LOW_CONFIDENCE",
        issueReason: "Attached evidence has low or unconfirmed confidence.",
      };
    case "INVALID_SOURCE":
      return {
        status: "INVALID_SOURCE",
        issueReason:
          "Attached evidence source URL is missing or marked rejected.",
      };
    default:
      return {
        status: "MISSING_EVIDENCE",
        issueReason: "No valid evidence citation found.",
      };
  }
}

function evaluateSingleRule(
  rule: DemoEligibilityRuleSpec,
  profile: UserProfile | null,
  now: Date
): RequirementFinding {
  const { status: evidenceStatus, issueReason: evidenceIssue } =
    evaluateEvidenceSet(rule.evidence, now, Boolean(rule.contradictory));

  let rawOutcome: RequirementOutcome = "UNKNOWN";
  let reason = "";
  const missingFields: string[] = [];

  if (!profile) {
    missingFields.push("profile");
    reason = "Competitor profile has not been configured yet.";
  } else {
    switch (rule.rule_category) {
      case "age_min": {
        const minAge = Number(rule.expected_value.min_age ?? 18);
        const age = profile.birth_date
          ? calculateAgeYears(profile.birth_date, now)
          : null;
        if (age === null) {
          missingFields.push("birth_date");
          reason = "Birth date is missing or invalid in profile.";
        } else if (age >= minAge) {
          rawOutcome = "SATISFIED";
          reason = `Verified age (${age}) meets the minimum requirement (${minAge}+).`;
        } else {
          rawOutcome = "NOT_SATISFIED";
          reason = `Verified age (${age}) is below the minimum requirement (${minAge}+).`;
        }
        break;
      }
      case "country_allowlist": {
        const allowed = Array.isArray(rule.expected_value.allowed_countries)
          ? (rule.expected_value.allowed_countries as string[]).map((c) =>
              c.toUpperCase()
            )
          : [];
        const userCountry = profile.country_code?.trim().toUpperCase();
        if (!userCountry) {
          missingFields.push("country_code");
          reason = "Country of residence is missing from profile.";
        } else if (allowed.includes(userCountry)) {
          rawOutcome = "SATISFIED";
          reason = `Country of residence (${userCountry}) is within the eligible list.`;
        } else {
          rawOutcome = "NOT_SATISFIED";
          reason = `Country of residence (${userCountry}) is not in the eligible list (${allowed.join(", ")}).`;
        }
        break;
      }
      case "student_status": {
        const requiredStudent = Boolean(rule.expected_value.is_student);
        if (profile.is_student === requiredStudent) {
          rawOutcome = "SATISFIED";
          reason = requiredStudent
            ? "Active student status confirmed in profile."
            : "Non-student status matches requirement.";
        } else {
          rawOutcome = "NOT_SATISFIED";
          reason = requiredStudent
            ? "Opportunity requires active student status, which is disabled in your profile."
            : "Opportunity excludes active students.";
        }
        break;
      }
      case "experience_level": {
        const minExp = (rule.expected_value.min_experience ??
          "beginner") as ExperienceLevel;
        const userRank = EXPERIENCE_RANK[profile.experience_level] ?? 0;
        const reqRank = EXPERIENCE_RANK[minExp] ?? 0;
        if (userRank >= reqRank) {
          rawOutcome = "SATISFIED";
          reason = `Experience level (${profile.experience_level}) satisfies minimum (${minExp}).`;
        } else {
          rawOutcome = "NOT_SATISFIED";
          reason = `Experience level (${profile.experience_level}) is below required (${minExp}).`;
        }
        break;
      }
      case "team_size": {
        rawOutcome = "UNKNOWN";
        missingFields.push("team_size");
        reason =
          "Team size context is not specified in user profile; verify team composition upon registration.";
        break;
      }
      default: {
        rawOutcome = "UNKNOWN";
        reason = "Rule requires manual verification against official guidelines.";
      }
    }
  }

  let finalOutcome: RequirementOutcome = rawOutcome;
  if (
    rule.is_mandatory &&
    rawOutcome === "SATISFIED" &&
    evidenceStatus !== "VERIFIED_FRESH"
  ) {
    finalOutcome = "UNKNOWN";
    reason = `${reason} Downgraded to manual verification: ${evidenceIssue ?? "evidence is not verified-fresh"}.`;
  }

  return {
    rule_id: rule.id,
    rule_category: rule.rule_category,
    is_mandatory: rule.is_mandatory,
    description: rule.description,
    outcome: finalOutcome,
    evidence_status: evidenceStatus,
    has_evidence: rule.evidence.length > 0,
    reason,
    missing_fields: missingFields,
    evidence: rule.evidence,
  };
}

export function evaluateDemoEligibility(
  opp: DemoOpportunityRecord,
  profile: UserProfile | null
): EligibilityAssessment {
  const now = new Date();
  const findings = opp.rules.map((r) => evaluateSingleRule(r, profile, now));

  const mandatoryFailed = findings.some(
    (f) => f.is_mandatory && f.outcome === "NOT_SATISFIED"
  );
  const mandatoryUnknown = findings.some(
    (f) =>
      f.is_mandatory &&
      (f.outcome === "UNKNOWN" || f.outcome === "NEEDS_MANUAL_REVIEW")
  );

  let status: AssessmentStatus = "ELIGIBLE";
  let summaryReason =
    "All mandatory requirements passed with verified-fresh evidence.";

  if (mandatoryFailed) {
    status = "INELIGIBLE";
    summaryReason =
      "Ineligible: 1 or more mandatory requirements failed based on your profile.";
  } else if (mandatoryUnknown || findings.length === 0) {
    status = "NEEDS_VERIFICATION";
    const unknownCount = findings.filter(
      (f) => f.is_mandatory && f.outcome !== "SATISFIED"
    ).length;
    summaryReason =
      findings.length === 0
        ? "Needs Verification: No structured eligibility rules are attached to this sample opportunity."
        : `Needs Verification: ${unknownCount} mandatory requirement(s) require verification (missing profile attributes, stale/unverified evidence, or manual review needed).`;
  }

  return {
    id: `demo-assess-${opp.detail.id}`,
    user_id: DEMO_USER_ID,
    opportunity_id: opp.detail.id,
    status,
    summary_reason: summaryReason,
    detailed_findings: findings,
    evaluated_at: now.toISOString(),
  };
}

function normalizeToken(s: string): string {
  return s.trim().toLowerCase();
}

export function evaluateDemoMatch(
  opp: DemoOpportunityRecord,
  profile: UserProfile | null,
  assessment: EligibilityAssessment | null
): OpportunityMatchScore {
  const now = new Date();
  const oppData = opp.detail;

  const factors: FactorScoreBreakdown[] = [];
  const missingSkills: string[] = [];
  const missingTechnologies: string[] = [];
  const recommendations: string[] = [];

  // 1. Skills Overlap (max_points: 35)
  const reqSkills = opp.required_skills;
  const userSkills = (profile?.skills ?? []).map(normalizeToken);
  if (!profile || userSkills.length === 0 || reqSkills.length === 0) {
    const isProfileMissing = !profile || userSkills.length === 0;
    factors.push({
      factor_id: "skills_overlap",
      factor_name: "Skills Overlap",
      weight: 0.35,
      earned_points: 0,
      max_points: 35,
      is_available: false,
      status: isProfileMissing
        ? "UNKNOWN_PROFILE_DATA"
        : "UNKNOWN_OPPORTUNITY_DATA",
      explanation: isProfileMissing
        ? "Profile skills are empty; cannot evaluate skill overlap."
        : "Opportunity has no structured skill requirements.",
      matched_items: [],
      missing_items: reqSkills,
      unavailable_reason: isProfileMissing
        ? "Missing skills in competitor profile"
        : "No structured skills listed",
    });
    if (reqSkills.length > 0) missingSkills.push(...reqSkills);
  } else {
    const matched = reqSkills.filter((rs) =>
      userSkills.some(
        (us) =>
          us.includes(normalizeToken(rs)) || normalizeToken(rs).includes(us)
      )
    );
    const missing = reqSkills.filter((rs) => !matched.includes(rs));
    missingSkills.push(...missing);
    const pct = matched.length / reqSkills.length;
    factors.push({
      factor_id: "skills_overlap",
      factor_name: "Skills Overlap",
      weight: 0.35,
      earned_points: Math.round(pct * 35),
      max_points: 35,
      is_available: true,
      status: "AVAILABLE",
      explanation: `Matched ${matched.length} of ${reqSkills.length} target skills.`,
      matched_items: matched,
      missing_items: missing,
    });
  }

  // 2. Technology Stack Overlap (max_points: 30)
  const reqTags = oppData.technologies;
  const userTech = (profile?.primary_technologies ?? []).map(normalizeToken);
  if (!profile || userTech.length === 0 || reqTags.length === 0) {
    const isProfileMissing = !profile || userTech.length === 0;
    factors.push({
      factor_id: "technology_stack",
      factor_name: "Technology Stack",
      weight: 0.3,
      earned_points: 0,
      max_points: 30,
      is_available: false,
      status: isProfileMissing
        ? "UNKNOWN_PROFILE_DATA"
        : "UNKNOWN_OPPORTUNITY_DATA",
      explanation: isProfileMissing
        ? "Primary technologies are empty in profile."
        : "Opportunity has no listed technology tags.",
      matched_items: [],
      missing_items: reqTags,
      unavailable_reason: isProfileMissing
        ? "Missing primary technologies in profile"
        : "No technology tags listed",
    });
    if (reqTags.length > 0) missingTechnologies.push(...reqTags);
  } else {
    const matched = reqTags.filter((rt) =>
      userTech.some(
        (ut) =>
          ut.includes(normalizeToken(rt)) || normalizeToken(rt).includes(ut)
      )
    );
    const missing = reqTags.filter((rt) => !matched.includes(rt));
    missingTechnologies.push(...missing);
    const pct = matched.length / reqTags.length;
    factors.push({
      factor_id: "technology_stack",
      factor_name: "Technology Stack",
      weight: 0.3,
      earned_points: Math.round(pct * 30),
      max_points: 30,
      is_available: true,
      status: "AVAILABLE",
      explanation: `Matched ${matched.length} of ${reqTags.length} opportunity technologies.`,
      matched_items: matched,
      missing_items: missing,
    });
  }

  // 3. Experience Level (max_points: 20)
  if (!profile || !opp.required_experience) {
    factors.push({
      factor_id: "experience_level",
      factor_name: "Experience Level",
      weight: 0.2,
      earned_points: 0,
      max_points: 20,
      is_available: false,
      status: !profile ? "UNKNOWN_PROFILE_DATA" : "UNKNOWN_OPPORTUNITY_DATA",
      explanation: "Experience level requirement or profile is missing.",
      matched_items: [],
      missing_items: [],
      unavailable_reason: "Experience level context unavailable",
    });
  } else {
    const uRank = EXPERIENCE_RANK[profile.experience_level] ?? 1;
    const rRank = EXPERIENCE_RANK[opp.required_experience] ?? 1;
    const pct = uRank >= rRank ? 1 : Math.max(0.4, 1 - (rRank - uRank) * 0.3);
    factors.push({
      factor_id: "experience_level",
      factor_name: "Experience Level",
      weight: 0.2,
      earned_points: Math.round(pct * 20),
      max_points: 20,
      is_available: true,
      status: "AVAILABLE",
      explanation: `Your level (${profile.experience_level}) vs target (${opp.required_experience}).`,
      matched_items: uRank >= rRank ? [profile.experience_level] : [],
      missing_items: uRank < rRank ? [opp.required_experience] : [],
    });
  }

  // 4. Time Commitment (max_points: 15)
  if (!profile || !opp.estimated_hours_per_week) {
    factors.push({
      factor_id: "time_commitment",
      factor_name: "Time Commitment",
      weight: 0.15,
      earned_points: 0,
      max_points: 15,
      is_available: false,
      status: !profile ? "UNKNOWN_PROFILE_DATA" : "UNKNOWN_OPPORTUNITY_DATA",
      explanation: "Weekly hours estimate is unavailable.",
      matched_items: [],
      missing_items: [],
      unavailable_reason: "Weekly hours estimate unavailable",
    });
  } else {
    const ratio = Math.min(
      1,
      profile.available_hours_per_week / opp.estimated_hours_per_week
    );
    factors.push({
      factor_id: "time_commitment",
      factor_name: "Time Commitment",
      weight: 0.15,
      earned_points: Math.round(ratio * 15),
      max_points: 15,
      is_available: true,
      status: "AVAILABLE",
      explanation: `${profile.available_hours_per_week} hrs/wk available vs ~${opp.estimated_hours_per_week} hrs/wk recommended.`,
      matched_items:
        ratio >= 0.8 ? [`${profile.available_hours_per_week} hrs/wk`] : [],
      missing_items:
        ratio < 0.8 ? [`${opp.estimated_hours_per_week} hrs/wk`] : [],
    });
  }

  const availableFactors = factors.filter((f) => f.is_available);
  const availableMaxPoints = availableFactors.reduce(
    (acc, f) => acc + f.max_points,
    0
  );
  const availableEarnedPoints = availableFactors.reduce(
    (acc, f) => acc + f.earned_points,
    0
  );
  const totalMaxPoints = factors.reduce((acc, f) => acc + f.max_points, 0);

  const coveragePercentage =
    totalMaxPoints > 0
      ? Math.round((availableMaxPoints / totalMaxPoints) * 100)
      : 0;

  const overallScore =
    availableMaxPoints > 0
      ? Math.round((availableEarnedPoints / availableMaxPoints) * 100)
      : 0;

  const confidence: MatchConfidence =
    coveragePercentage >= 80
      ? "HIGH"
      : coveragePercentage >= 50
      ? "MEDIUM"
      : "LOW";

  const eligibilityStatus: MatchEligibilityContext = assessment
    ? (assessment.status as MatchEligibilityContext)
    : "NOT_ASSESSED";

  const isActionable =
    eligibilityStatus !== "INELIGIBLE" && coveragePercentage >= 50;

  if (missingSkills.length > 0) {
    recommendations.push(
      `Consider highlighting or upskilling in: ${missingSkills.slice(0, 3).join(", ")}.`
    );
  }
  if (missingTechnologies.length > 0) {
    recommendations.push(
      `Review starter docs for: ${missingTechnologies.slice(0, 3).join(", ")}.`
    );
  }
  if (eligibilityStatus === "INELIGIBLE") {
    recommendations.push(
      "You are currently marked INELIGIBLE for a mandatory rule; match score does not override eligibility."
    );
  } else if (eligibilityStatus === "NEEDS_VERIFICATION") {
    recommendations.push(
      "Complete profile verification items in the Eligibility section before registering."
    );
  }

  const strongestFactors = [...availableFactors]
    .sort(
      (a, b) =>
        b.earned_points / b.max_points - a.earned_points / a.max_points
    )
    .slice(0, 2)
    .map(
      (f) =>
        `${f.factor_name} (${Math.round((f.earned_points / f.max_points) * 100)}%)`
    );
  const weakestFactors = [...availableFactors]
    .sort(
      (a, b) =>
        a.earned_points / a.max_points - b.earned_points / b.max_points
    )
    .slice(0, 2)
    .map(
      (f) =>
        `${f.factor_name} (${Math.round((f.earned_points / f.max_points) * 100)}%)`
    );

  return {
    id: `demo-match-${oppData.id}`,
    user_id: DEMO_USER_ID,
    opportunity_id: oppData.id,
    overall_score: overallScore,
    coverage_percentage: coveragePercentage,
    confidence,
    eligibility_status: eligibilityStatus,
    is_actionable: isActionable,
    action_recommendation:
      eligibilityStatus === "INELIGIBLE"
        ? "Not actionable due to failed mandatory eligibility requirement."
        : isActionable
        ? "Strong candidate for execution planning; verify any pending rules."
        : "Add more profile skills/technologies to increase match confidence.",
    factor_breakdowns: factors,
    strongest_factors: strongestFactors,
    weakest_factors: weakestFactors,
    missing_skills: missingSkills,
    missing_technologies: missingTechnologies,
    improvement_recommendations: recommendations,
    calculated_at: now.toISOString(),
    algorithm_version: "demo-ts-1.0.0",
  };
}

export function generateDemoStrategy(
  opp: DemoOpportunityRecord,
  profile: UserProfile | null,
  assessment: EligibilityAssessment | null,
  matchScore: OpportunityMatchScore | null
): OpportunityStrategy {
  const now = new Date();
  const oppData = opp.detail;
  const eligibilityContext: MatchEligibilityContext = assessment
    ? (assessment.status as MatchEligibilityContext)
    : "NOT_ASSESSED";
  const isActionable = eligibilityContext !== "INELIGIBLE";

  const advisoryWarnings: string[] = [
    "DEMO MODE: Generated locally in your browser using deterministic rules (no live Gemini AI call).",
  ];
  if (eligibilityContext === "INELIGIBLE") {
    advisoryWarnings.push(
      "INELIGIBLE FOR PARTICIPATION: A mandatory requirement failed. Strategy is provided for inspection only."
    );
  } else if (eligibilityContext === "NEEDS_VERIFICATION") {
    advisoryWarnings.push(
      "ELIGIBILITY PENDING: Verify missing profile or evidence items before final submission."
    );
  }

  const stackSummary =
    oppData.technologies.length > 0
      ? oppData.technologies.slice(0, 4).join(", ")
      : "TypeScript, Next.js, PostgreSQL";

  const primaryRule = opp.rules[0];

  const traceabilityMatrix: RequirementCoverageItem[] = opp.rules.map(
    (rule) => ({
      rule_id: rule.id,
      category: rule.rule_category,
      requirement_description: rule.description,
      proposed_feature:
        "Verified compliance checklist & automated pre-submission validation",
      source_or_evidence_reference:
        rule.evidence[0]?.source_title ?? "Demo Fixture Specification",
      coverage_status: "ADDRESSED",
      notes: "Mapped directly to MVP compliance verification step.",
    })
  );

  return {
    id: `demo-strategy-${oppData.id}`,
    user_id: DEMO_USER_ID,
    opportunity_id: oppData.id,
    generation_mode: "DETERMINISTIC",
    algorithm_version: "demo-ts-1.0.0",
    is_actionable: isActionable,
    eligibility_context: eligibilityContext,
    matching_score: matchScore?.overall_score ?? null,
    matching_confidence: matchScore?.confidence ?? null,
    advisory_warnings: advisoryWarnings,
    opportunity_understanding: {
      title: oppData.title,
      category: oppData.category,
      organizer: oppData.organization_name,
      core_challenge: oppData.short_description,
      deliverables: [
        "Working functional prototype aligned with core challenge scope",
        "Clear architecture documentation and reproducible setup steps",
        "Evidence-backed demo walkthrough addressing stated criteria",
      ],
      explicit_technologies: oppData.technologies,
      eligibility_constraints: opp.rules.map((r) => r.description),
      submission_requirements: [
        "Public repository or reproducible demo package",
        "Walkthrough documentation and verification checklist",
      ],
      judging_criteria: [
        "Technical correctness & reliability",
        "Evidence-backed clarity & differentiation",
      ],
      deadlines: [oppData.submission_deadline_at],
      extracted_requirements: opp.rules.map((r) => ({
        rule_id: r.id,
        evidence_id: r.evidence[0]?.evidence_id ?? null,
        source_id: r.evidence[0]?.source_id ?? null,
        category: r.rule_category,
        statement: r.description,
        provenance: r.evidence[0]
          ? "VERIFIED_ORGANIZER"
          : "CURATED_INTERPRETATION",
        source_url: r.evidence[0]?.source_url ?? null,
      })),
    },
    concepts: [
      {
        id: "concept-1",
        name: `Evidence-First ${oppData.technologies[0] ?? "Full-Stack"} Core`,
        pitch: `Build a deterministic, verifiable solution for ${oppData.title} using ${stackSummary}.`,
        problem_statement: `Participants often fail ${oppData.category} evaluations due to unverified assumptions or brittle integrations.`,
        target_user: "Technical judges and end-users evaluating reliability.",
        proposed_solution: `A modular architecture combining ${stackSummary} with explicit validation gates and transparent telemetry.`,
        core_workflow: [
          "Ingest and validate structured domain inputs",
          "Execute deterministic core logic with clear audit logs",
          "Present explainable results and exportable verification artifacts",
        ],
        fit_rationale: profile
          ? `Aligned with ${profile.full_name}'s ${profile.experience_level} background and ${profile.available_hours_per_week} hrs/wk pace.`
          : "Scoped for rapid deterministic delivery.",
        differentiator:
          "Separates verified facts from assumptions with zero silent failures.",
        technical_challenge:
          "Keeping state deterministic and reproducible under strict deadline constraints.",
        feasibility_assessment:
          "High feasibility — uses proven, zero-cost components.",
        addressed_requirements: opp.rules.map((r) => r.description),
        validation_assumptions: [
          "Sample data clearly labeled vs live organizer requirements.",
        ],
      },
      {
        id: "concept-2",
        name: "Automated Compliance & QA Harness",
        pitch:
          "A lightweight verification companion that validates outputs against organizer rules before submission.",
        problem_statement:
          "Manual submission checks miss edge-case eligibility or formatting constraints.",
        target_user: "Engineering teams preparing final hackathon deliverables.",
        proposed_solution:
          "Schema-driven pre-flight checks paired with an interactive status dashboard.",
        core_workflow: [
          "Load rule constraints",
          "Run automated assertions",
          "Generate submission-ready report",
        ],
        fit_rationale:
          "Strong fit for TypeScript/Rust validation workflows.",
        differentiator: "Deterministic pass/fail reporting with zero guesswork.",
        technical_challenge: "Handling missing or stale evidence gracefully.",
        feasibility_assessment: "Very high feasibility within a single sprint.",
        addressed_requirements: opp.rules.map((r) => r.description),
        validation_assumptions: [
          "All checks run deterministically without external paid APIs.",
        ],
      },
    ],
    recommended_concept_id: "concept-1",
    differentiation: [
      {
        concept_id: "concept-1",
        conventional_aspects: ["Standard UI dashboard", "Basic CRUD workflow"],
        distinctive_aspects: [
          "Explicit evidence provenance and freshness tracking",
          "Deterministic fallback without paid AI dependencies",
        ],
        evidence_basis: opp.rules
          .filter((r) => r.evidence.length > 0)
          .map((r) => r.description),
        competing_approaches: [
          "AI-only wrappers without deterministic rule verification",
        ],
        unknown_factors: [
          "Final judging panel weighting across secondary criteria",
        ],
      },
    ],
    technical_architecture: {
      recommended_concept_id: "concept-1",
      frontend: "Next.js 15 + TypeScript + Tailwind CSS",
      backend: "Modular domain engine with strict schema validation",
      database:
        "Relational schema with explicit integrity constraints (or browser-local storage in static demo)",
      ai_model: null,
      external_integrations: [],
      data_flow: [
        "Input validation -> Deterministic rule evaluation -> Explainable UI output",
      ],
      modules: [
        {
          name: "Domain Validation Core",
          responsibility:
            "Enforces deterministic rules and provenance invariants",
          technologies: oppData.technologies.slice(0, 3),
        },
        {
          name: "Interactive Workspace UI",
          responsibility:
            "Displays explainable findings and milestone progress",
          technologies: ["Next.js", "React", "Tailwind CSS"],
        },
      ],
      security_considerations: [
        "No secrets or service-role keys exposed in client bundles",
        "Strict input validation at boundaries",
      ],
      deployment_considerations: [
        "Supports static edge hosting in demo mode and full-stack container deployment in production",
      ],
    },
    mvp_definition: {
      core_journey: `Discover ${oppData.title} -> verify eligibility -> generate deterministic plan -> track execution milestones.`,
      must_build: [
        {
          id: "mvp-1",
          title: "Core Domain Engine",
          description: "Deterministic input validation and scoring pipeline",
          addressed_rule_id: primaryRule?.id ?? null,
          is_essential: true,
        },
        {
          id: "mvp-2",
          title: "Explainable UI & Verification View",
          description:
            "Clear status badges, evidence citations, and progress tracking",
          addressed_rule_id: null,
          is_essential: true,
        },
      ],
      should_build: [
        {
          id: "mvp-3",
          title: "Execution Task Checklist",
          description: "Track milestone completion across sprints",
          addressed_rule_id: null,
          is_essential: false,
        },
      ],
      could_build: [],
      explicitly_deferred: [
        "Non-essential OAuth providers or billing integrations",
        "Speculative analytics dashboards",
      ],
      must_work_live: [
        "Deterministic eligibility & evidence status badges",
        "Execution progress persistence",
      ],
      acceptable_mocks: [
        "Curated demonstration fixtures clearly labeled as sample data",
      ],
      unacceptable_mocks: [
        "Fabricated organizer eligibility confirmations",
      ],
    },
    implementation_roadmap: [
      {
        id: "ms-1",
        name: "Foundation & Rule Grounding",
        phase: "Phase 1",
        objective: "Lock down schema, constraints, and core domain logic.",
        tasks: [
          "Verify organizer requirements and edge cases",
          "Implement core deterministic domain module",
        ],
        dependencies: [],
        deliverables: ["Passing unit tests for core logic"],
        acceptance_criteria: ["All domain invariants verified"],
        estimated_effort_range: "4-6 hours",
        risks: ["Scope creep on secondary features"],
        verification_method: "Automated unit test run",
      },
      {
        id: "ms-2",
        name: "End-to-End Integration & UI",
        phase: "Phase 2",
        objective: "Connect UI workflows, empty states, and error handling.",
        tasks: [
          "Build main interactive workflow views",
          "Verify responsive layout and accessibility",
        ],
        dependencies: ["ms-1"],
        deliverables: ["Production build with 0 TypeScript/lint errors"],
        acceptance_criteria: ["Typecheck, lint, and build pass"],
        estimated_effort_range: "6-8 hours",
        risks: ["Unhandled loading or missing-data states"],
        verification_method: "Typecheck, lint, and E2E walkthrough",
      },
      {
        id: "ms-3",
        name: "Hardening & Demo Polish",
        phase: "Phase 3",
        objective: "Rehearse demo flow and finalize documentation.",
        tasks: [
          "Run full regression verification",
          "Prepare concise README and demo script",
        ],
        dependencies: ["ms-2"],
        deliverables: ["Verified release candidate"],
        acceptance_criteria: ["Clean fresh-browser rehearsal passes"],
        estimated_effort_range: "3-4 hours",
        risks: ["Last-minute environment mismatch"],
        verification_method: "Clean build & fresh-browser rehearsal",
      },
    ],
    risk_register: [
      {
        category: "Eligibility",
        description: "Unverified Requirement Assumptions",
        severity: "MEDIUM",
        likelihood: "MEDIUM",
        mitigation:
          "Cross-check all NEEDS_VERIFICATION items against official rules.",
        validation_action: "Review evidence citations before registration.",
      },
    ],
    demo_and_submission: {
      demo_narrative:
        "Show opportunity discovery -> deterministic eligibility + evidence badges -> explainable match -> strategy & execution workspace.",
      key_journey: "Discovery -> Eligibility -> Strategy -> Execution",
      must_work_live: [
        "Opportunities Catalog & Search",
        "Eligibility & Evidence Status Badges",
        "Execution Workspace Progress",
      ],
      sample_data_features: ["Curated sample opportunities dataset"],
      evidence_to_collect: ["Build logs", "Test pass summary"],
      required_artifacts: ["Repository link", "Deployment URL"],
      submission_checklist: opp.rules.map((r, idx) => ({
        item_key: `chk-${idx + 1}`,
        label: `Confirm rule: ${r.description}`,
        is_mandatory: r.is_mandatory,
        source_rule_id: r.id,
        verification_guidance:
          "Verify against official organizer documentation before submitting.",
      })),
    },
    traceability_matrix: traceabilityMatrix,
    generation_notes:
      "Deterministic Demo Strategy: Generated locally in-browser without calling Gemini or external AI models.",
    calculated_at: now.toISOString(),
  };
}
