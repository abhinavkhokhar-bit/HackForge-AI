// HackForge AI — Typed Opportunity API Client
// Standardized RFC 7807 error handling and typed query parameters.

import { isDemoMode } from "./demo/config";
import {
  demoCreateMilestone,
  demoCreateOrInitPlan,
  demoCreateTask,
  demoDeleteMilestone,
  demoDeletePlan,
  demoDeleteTask,
  demoEvaluateEligibility,
  demoEvaluateMatch,
  demoFetchAllMatches,
  demoFetchEligibility,
  demoFetchMatch,
  demoFetchOpportunities,
  demoFetchOpportunityDetail,
  demoFetchOpportunityPlan,
  demoFetchPlanById,
  demoFetchProfile,
  demoFetchProgress,
  demoFetchSaved,
  demoFetchStrategy,
  demoFetchStrategyById,
  demoFetchUserPlans,
  demoGenerateStrategy,
  demoPatchProfile,
  demoRemoveSaved,
  demoSaveOpportunity,
  demoUpdateMilestone,
  demoUpdatePlan,
  demoUpdateTask,
  demoUpsertProfile,
} from "./demo/storage";

export type OpportunityCategory =
  | "hackathon"
  | "competition"
  | "fellowship"
  | "grant"
  | "developer_program"
  | "internship"
  | "other";

export type OpportunityStatus =
  | "draft"
  | "published"
  | "active"
  | "submission_closed"
  | "archived"
  | "cancelled";

export type OpportunityFormat = "online" | "in_person" | "hybrid";

export type SourceType =
  | "official_rules"
  | "portal_page"
  | "tos"
  | "sponsor_guide"
  | "announcement"
  | "official_announcement"
  | "other";

export type SourceVerificationStatus =
  | "verified"
  | "unconfirmed"
  | "outdated"
  | "rejected";

export type OpportunitySort =
  | "deadline_asc"
  | "deadline_desc"
  | "prize_desc"
  | "newest"
  | "featured";

export interface OpportunitySummary {
  id: string;
  slug: string;
  title: string;
  organization_name: string;
  short_description: string;
  format: OpportunityFormat;
  category: OpportunityCategory;
  website_url?: string | null;
  application_url?: string | null;
  location_city?: string | null;
  location_country_code?: string | null;
  total_prize_pool_usd: number;
  submission_deadline_at: string;
  is_featured: boolean;
  status: OpportunityStatus;
  verified_at?: string | null;
  confidence_score: number;
  technologies: string[];
  is_saved: boolean;
}

export interface OpportunitySource {
  id: string;
  opportunity_id: string;
  source_type: SourceType;
  canonical_url: string;
  source_title: string;
  source_publisher?: string | null;
  retrieved_at: string;
  verification_status: SourceVerificationStatus;
  notes?: string | null;
  created_at: string;
}

export interface RequirementEvidence {
  id: string;
  eligibility_rule_id?: string | null;
  source_id: string;
  opportunity_id?: string | null;
  verbatim_text: string;
  section_reference?: string | null;
  confidence_level: string;
  verified_at: string;
  created_at: string;
}

export interface OpportunityDetail {
  id: string;
  slug: string;
  title: string;
  organization_name: string;
  short_description: string;
  full_description: string;
  format: OpportunityFormat;
  category: OpportunityCategory;
  website_url?: string | null;
  application_url?: string | null;
  location_city?: string | null;
  location_country_code?: string | null;
  total_prize_pool_usd: number;
  registration_start_at: string;
  submission_deadline_at: string;
  event_start_at: string;
  event_end_at: string;
  is_featured: boolean;
  status: OpportunityStatus;
  verified_at?: string | null;
  verified_by?: string | null;
  confidence_score: number;
  technologies: string[];
  timezone: string;
  published_at?: string | null;
  created_at: string;
  updated_at: string;
  sources: OpportunitySource[];
  evidence: RequirementEvidence[];
  is_saved: boolean;
}

export interface PaginationMetadata {
  page: number;
  page_size: number;
  total_records: number;
  total_pages: number;
}

export interface PaginatedOpportunitiesResponse {
  data: OpportunitySummary[];
  pagination: PaginationMetadata;
}

export interface OpportunityListQuery {
  q?: string;
  category?: OpportunityCategory | "";
  format?: OpportunityFormat | "";
  location?: string;
  remote?: boolean;
  technology?: string;
  status?: string;
  page?: number;
  per_page?: number;
  sort?: OpportunitySort;
}

export interface SavedOpportunityItem {
  id: string;
  opportunity_id: string;
  notes?: string | null;
  priority: string;
  created_at: string;
  opportunity: OpportunitySummary;
}

export type DegreeLevel =
  | "high_school"
  | "undergraduate"
  | "masters"
  | "phd"
  | "bootcamp"
  | "none";

export type ExperienceLevel =
  | "beginner"
  | "intermediate"
  | "advanced"
  | "expert";

export interface UserProfile {
  user_id: string;
  full_name: string;
  country_code: string;
  residence_region?: string | null;
  birth_date: string;
  is_student: boolean;
  academic_institution?: string | null;
  graduation_year?: number | null;
  degree_level?: DegreeLevel | null;
  skills: string[];
  primary_technologies: string[];
  experience_level: ExperienceLevel;
  available_hours_per_week: number;
  portfolio_url?: string | null;
  github_handle?: string | null;
  created_at: string;
  updated_at: string;
}

export interface CreateProfileRequest {
  full_name: string;
  country_code: string;
  residence_region?: string | null;
  birth_date: string;
  is_student: boolean;
  academic_institution?: string | null;
  graduation_year?: number | null;
  degree_level?: DegreeLevel | null;
  skills?: string[];
  primary_technologies?: string[];
  experience_level: ExperienceLevel;
  available_hours_per_week?: number;
  portfolio_url?: string | null;
  github_handle?: string | null;
}

export interface UpdateProfileRequest {
  full_name?: string;
  country_code?: string;
  residence_region?: string | null;
  birth_date?: string | null;
  is_student?: boolean;
  academic_institution?: string | null;
  graduation_year?: number | null;
  degree_level?: DegreeLevel | null;
  skills?: string[];
  primary_technologies?: string[];
  experience_level?: ExperienceLevel;
  available_hours_per_week?: number;
  portfolio_url?: string | null;
  github_handle?: string | null;
}

export interface ProblemDetails {
  type: string;
  title: string;
  status: number;
  detail: string;
  instance: string;
}

export class ApiClientError extends Error {
  public status: number;
  public problem?: ProblemDetails;

  constructor(message: string, status: number, problem?: ProblemDetails) {
    super(message);
    this.name = "ApiClientError";
    this.status = status;
    this.problem = problem;
  }
}

const getApiBaseUrl = (): string => {
  if (typeof window !== "undefined") {
    return process.env.NEXT_PUBLIC_API_BASE_URL || "http://localhost:8080";
  }
  return (
    process.env.API_BASE_URL ||
    process.env.NEXT_PUBLIC_API_BASE_URL ||
    "http://localhost:8080"
  );
};

/**
 * Builds standard headers including optional Bearer token.
 */
function buildHeaders(token?: string | null): HeadersInit {
  const headers: HeadersInit = {
    Accept: "application/json",
    "Content-Type": "application/json",
  };
  const effectiveToken =
    token ??
    (typeof window !== "undefined"
      ? window.localStorage.getItem("hackforge_access_token")
      : null);
  if (effectiveToken) {
    headers["Authorization"] = `Bearer ${effectiveToken}`;
  }
  return headers;
}

/**
 * Parses response or extracts RFC 7807 Problem Details on failure.
 */
async function handleResponse<T>(res: Response): Promise<T> {
  if (res.status === 204) {
    return {} as T;
  }

  const contentType = res.headers.get("content-type");
  const isJson = contentType && contentType.includes("application/json");

  if (!res.ok) {
    let errorDetail = `Request failed with status ${res.status}`;
    let problem: ProblemDetails | undefined;

    if (isJson) {
      try {
        const body = await res.json();
        if (body.title && body.detail) {
          problem = body as ProblemDetails;
          errorDetail = `${body.title}: ${body.detail}`;
        } else if (body.message) {
          errorDetail = body.message;
        }
      } catch {
        // Fallback to generic message
      }
    }
    throw new ApiClientError(errorDetail, res.status, problem);
  }

  if (!isJson) {
    throw new ApiClientError(
      "Invalid response: server did not return application/json",
      res.status
    );
  }

  return res.json() as Promise<T>;
}

/**
 * Fetches paginated opportunities matching query filters.
 */
export async function fetchOpportunities(
  query: OpportunityListQuery = {},
  token?: string | null
): Promise<PaginatedOpportunitiesResponse> {
  if (isDemoMode()) {
    return demoFetchOpportunities(query);
  }
  const base = getApiBaseUrl();
  const url = new URL(`${base}/api/v1/opportunities`);

  if (query.q) url.searchParams.set("q", query.q.trim());
  if (query.category) url.searchParams.set("category", query.category);
  if (query.format) url.searchParams.set("format", query.format);
  if (query.location) url.searchParams.set("location", query.location.trim());
  if (query.remote !== undefined && query.remote !== null) {
    url.searchParams.set("remote", query.remote ? "true" : "false");
  }
  if (query.technology) url.searchParams.set("technology", query.technology.trim());
  if (query.status) url.searchParams.set("status", query.status);
  if (query.page) url.searchParams.set("page", query.page.toString());
  if (query.per_page) url.searchParams.set("per_page", query.per_page.toString());
  if (query.sort) url.searchParams.set("sort", query.sort);

  const res = await fetch(url.toString(), {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  return handleResponse<PaginatedOpportunitiesResponse>(res);
}

/**
 * Fetches full opportunity detail including verified sources and requirement evidence.
 */
export async function fetchOpportunityDetail(
  idOrSlug: string,
  token?: string | null
): Promise<OpportunityDetail> {
  if (isDemoMode()) {
    try {
      return demoFetchOpportunityDetail(idOrSlug);
    } catch {
      throw new ApiClientError("Opportunity not found.", 404);
    }
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/opportunities/${encodeURIComponent(idOrSlug)}`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  return handleResponse<OpportunityDetail>(res);
}

/**
 * Saves/bookmarks an opportunity to the user workspace.
 */
export async function saveOpportunity(
  opportunityId: string,
  notes?: string,
  priority: string = "medium",
  token?: string | null
): Promise<{ id: string; opportunity_id: string; priority: string }> {
  if (isDemoMode()) {
    return demoSaveOpportunity(opportunityId, notes, priority);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/me/saved-opportunities`;

  const res = await fetch(url, {
    method: "POST",
    headers: buildHeaders(token),
    body: JSON.stringify({
      opportunity_id: opportunityId,
      notes,
      priority,
    }),
  });

  return handleResponse<{ id: string; opportunity_id: string; priority: string }>(res);
}

/**
 * Removes a saved opportunity bookmark.
 */
export async function removeSavedOpportunity(
  opportunityId: string,
  token?: string | null
): Promise<void> {
  if (isDemoMode()) {
    demoRemoveSaved(opportunityId);
    return;
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/me/saved-opportunities/${encodeURIComponent(opportunityId)}`;

  const res = await fetch(url, {
    method: "DELETE",
    headers: buildHeaders(token),
  });

  return handleResponse<void>(res);
}

/**
 * Fetches all saved opportunities for the authenticated user.
 */
export async function fetchSavedOpportunities(
  token?: string | null
): Promise<SavedOpportunityItem[]> {
  if (isDemoMode()) {
    return demoFetchSaved();
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/me/saved-opportunities`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  return handleResponse<SavedOpportunityItem[]>(res);
}

/**
 * Fetches current authenticated user profile.
 * Returns null if the profile has not yet been initialized (404).
 */
export async function fetchUserProfile(
  token?: string | null
): Promise<UserProfile | null> {
  if (isDemoMode()) {
    return demoFetchProfile();
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/me`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  if (res.status === 404) {
    return null;
  }

  return handleResponse<UserProfile>(res);
}

/**
 * Initializes or fully updates the current authenticated user's profile (PUT /api/v1/me).
 */
export async function upsertUserProfile(
  payload: CreateProfileRequest,
  token?: string | null
): Promise<UserProfile> {
  if (isDemoMode()) {
    return demoUpsertProfile(payload);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/me`;

  const res = await fetch(url, {
    method: "PUT",
    headers: buildHeaders(token),
    body: JSON.stringify(payload),
  });

  return handleResponse<UserProfile>(res);
}

/**
 * Partially updates specific fields on the current authenticated user's profile (PATCH /api/v1/me).
 */
export async function updateUserProfilePartial(
  payload: UpdateProfileRequest,
  token?: string | null
): Promise<UserProfile> {
  if (isDemoMode()) {
    return demoPatchProfile(payload);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/me`;

  const res = await fetch(url, {
    method: "PATCH",
    headers: buildHeaders(token),
    body: JSON.stringify(payload),
  });

  return handleResponse<UserProfile>(res);
}

export type AssessmentStatus = "ELIGIBLE" | "INELIGIBLE" | "NEEDS_VERIFICATION";

export type RequirementOutcome =
  | "SATISFIED"
  | "NOT_SATISFIED"
  | "UNKNOWN"
  | "NEEDS_MANUAL_REVIEW";

export type EvidenceEvaluationStatus =
  | "VERIFIED_FRESH"
  | "MISSING_EVIDENCE"
  | "STALE_EVIDENCE"
  | "LOW_CONFIDENCE"
  | "INVALID_SOURCE"
  | "CONTRADICTORY_EVIDENCE";

export interface RuleEvidenceFinding {
  evidence_id: string;
  source_id: string;
  source_url?: string | null;
  source_title?: string | null;
  source_verification_status?: string | null;
  verbatim_text: string;
  section_reference?: string | null;
  confidence_level: string;
  verified_at: string;
}

export interface RequirementFinding {
  rule_id: string;
  rule_category: string;
  description: string;
  is_mandatory: boolean;
  outcome: RequirementOutcome;
  reason: string;
  missing_fields: string[];
  evidence: RuleEvidenceFinding[];
  has_evidence: boolean;
  evidence_status?: EvidenceEvaluationStatus;
}

export interface EligibilityAssessment {
  id: string;
  user_id: string;
  opportunity_id: string;
  status: AssessmentStatus;
  summary_reason: string;
  detailed_findings: RequirementFinding[];
  evaluated_at: string;
}

/**
 * Triggers a deterministic eligibility assessment for the authenticated competitor.
 */
export async function evaluateEligibilityAssessment(
  idOrSlug: string,
  token?: string | null
): Promise<EligibilityAssessment> {
  if (isDemoMode()) {
    return demoEvaluateEligibility(idOrSlug);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/opportunities/${encodeURIComponent(idOrSlug)}/eligibility-assessment`;

  const res = await fetch(url, {
    method: "POST",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  return handleResponse<EligibilityAssessment>(res);
}

/**
 * Fetches an existing eligibility assessment for the authenticated user if previously run.
 */
export async function fetchEligibilityAssessment(
  idOrSlug: string,
  token?: string | null
): Promise<EligibilityAssessment | null> {
  if (isDemoMode()) {
    return demoFetchEligibility(idOrSlug);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/opportunities/${encodeURIComponent(idOrSlug)}/eligibility-assessment`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  if (res.status === 404) {
    return null;
  }

  return handleResponse<EligibilityAssessment>(res);
}

export type MatchConfidence = "HIGH" | "MEDIUM" | "LOW";

export type MatchEligibilityContext =
  | "ELIGIBLE"
  | "NEEDS_VERIFICATION"
  | "INELIGIBLE"
  | "NOT_ASSESSED";

export type FactorDataStatus =
  | "AVAILABLE"
  | "UNKNOWN_PROFILE_DATA"
  | "UNKNOWN_OPPORTUNITY_DATA"
  | "NOT_APPLICABLE";

export interface FactorScoreBreakdown {
  factor_id: string;
  factor_name: string;
  weight: number;
  earned_points: number;
  max_points: number;
  is_available: boolean;
  status: FactorDataStatus;
  explanation: string;
  matched_items: string[];
  missing_items: string[];
  unavailable_reason?: string | null;
}

export interface OpportunityMatchScore {
  id: string;
  user_id: string;
  opportunity_id: string;
  overall_score: number;
  coverage_percentage: number;
  confidence: MatchConfidence;
  eligibility_status: MatchEligibilityContext;
  is_actionable: boolean;
  action_recommendation: string;
  factor_breakdowns: FactorScoreBreakdown[];
  strongest_factors: string[];
  weakest_factors: string[];
  missing_skills: string[];
  missing_technologies: string[];
  improvement_recommendations: string[];
  calculated_at: string;
  algorithm_version: string;
}

/**
 * Evaluates the authenticated competitor's profile fit against an opportunity.
 */
export async function evaluateOpportunityMatch(
  idOrSlug: string,
  token?: string | null
): Promise<OpportunityMatchScore> {
  if (isDemoMode()) {
    return demoEvaluateMatch(idOrSlug);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/opportunities/${encodeURIComponent(idOrSlug)}/match`;

  const res = await fetch(url, {
    method: "POST",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  return handleResponse<OpportunityMatchScore>(res);
}

/**
 * Fetches an existing match score for the authenticated user on an opportunity.
 */
export async function fetchOpportunityMatch(
  idOrSlug: string,
  token?: string | null
): Promise<OpportunityMatchScore | null> {
  if (isDemoMode()) {
    return demoFetchMatch(idOrSlug);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/opportunities/${encodeURIComponent(idOrSlug)}/match`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  if (res.status === 404) {
    return null;
  }

  return handleResponse<OpportunityMatchScore>(res);
}

/**
 * Fetches ranked opportunity match scores for the authenticated user.
 */
export async function fetchUserMatches(
  limit: number = 20,
  offset: number = 0,
  token?: string | null
): Promise<OpportunityMatchScore[]> {
  if (isDemoMode()) {
    return demoFetchAllMatches().slice(offset, offset + limit);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/matches?limit=${limit}&offset=${offset}`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  return handleResponse<OpportunityMatchScore[]>(res);
}

// =============================================================================
// Strategy Intelligence Types & API Client (Prompt 08)
// =============================================================================

export type GenerationMode = "DETERMINISTIC" | "AI_ASSISTED" | "AI_FALLBACK";

export type InformationProvenance =
  | "VERIFIED_ORGANIZER"
  | "ORGANIZER_PROVIDED_UNVERIFIED"
  | "CURATED_INTERPRETATION"
  | "SYSTEM_INFERENCE"
  | "UNKNOWN";

export interface OpportunityRequirementClaim {
  rule_id?: string | null;
  evidence_id?: string | null;
  source_id?: string | null;
  category: string;
  statement: string;
  provenance: InformationProvenance;
  source_url?: string | null;
}

export interface OpportunityUnderstanding {
  title: string;
  category: string;
  organizer: string;
  core_challenge: string;
  deliverables: string[];
  explicit_technologies: string[];
  eligibility_constraints: string[];
  submission_requirements: string[];
  judging_criteria: string[];
  deadlines: string[];
  extracted_requirements: OpportunityRequirementClaim[];
}

export interface ProjectConcept {
  id: string;
  name: string;
  pitch: string;
  problem_statement: string;
  target_user: string;
  proposed_solution: string;
  core_workflow: string[];
  fit_rationale: string;
  differentiator: string;
  technical_challenge: string;
  feasibility_assessment: string;
  addressed_requirements: string[];
  validation_assumptions: string[];
}

export interface DifferentiationAnalysis {
  concept_id: string;
  conventional_aspects: string[];
  distinctive_aspects: string[];
  evidence_basis: string[];
  competing_approaches: string[];
  unknown_factors: string[];
}

export interface ArchitectureModule {
  name: string;
  responsibility: string;
  technologies: string[];
}

export interface TechnicalArchitecture {
  recommended_concept_id: string;
  frontend: string;
  backend: string;
  database: string;
  ai_model?: string | null;
  external_integrations: string[];
  data_flow: string[];
  modules: ArchitectureModule[];
  security_considerations: string[];
  deployment_considerations: string[];
}

export interface MvpFeature {
  id: string;
  title: string;
  description: string;
  addressed_rule_id?: string | null;
  is_essential: boolean;
}

export interface MvpDefinition {
  core_journey: string;
  must_build: MvpFeature[];
  should_build: MvpFeature[];
  could_build: MvpFeature[];
  explicitly_deferred: string[];
  must_work_live: string[];
  acceptable_mocks: string[];
  unacceptable_mocks: string[];
}

export interface ImplementationMilestone {
  id: string;
  name: string;
  phase: string;
  objective: string;
  tasks: string[];
  dependencies: string[];
  deliverables: string[];
  acceptance_criteria: string[];
  estimated_effort_range: string;
  risks: string[];
  verification_method: string;
}

export type RiskSeverity = "HIGH" | "MEDIUM" | "LOW";
export type RiskLikelihood = "HIGH" | "MEDIUM" | "LOW" | "UNKNOWN";

export interface RiskItem {
  category: string;
  description: string;
  severity: RiskSeverity;
  likelihood: RiskLikelihood;
  mitigation: string;
  validation_action: string;
}

export interface SubmissionChecklistItem {
  item_key: string;
  label: string;
  is_mandatory: boolean;
  source_rule_id?: string | null;
  verification_guidance: string;
}

export interface DemoSubmissionStrategy {
  demo_narrative: string;
  key_journey: string;
  must_work_live: string[];
  sample_data_features: string[];
  evidence_to_collect: string[];
  required_artifacts: string[];
  submission_checklist: SubmissionChecklistItem[];
}

export type RequirementCoverageStatus =
  | "ADDRESSED"
  | "PARTIALLY_ADDRESSED"
  | "NOT_ADDRESSED"
  | "NEEDS_VERIFICATION";

export interface RequirementCoverageItem {
  rule_id?: string | null;
  category: string;
  requirement_description: string;
  proposed_feature: string;
  source_or_evidence_reference: string;
  coverage_status: RequirementCoverageStatus;
  notes: string;
}

export interface OpportunityStrategy {
  id: string;
  user_id: string;
  opportunity_id: string;
  generation_mode: GenerationMode;
  algorithm_version: string;
  is_actionable: boolean;
  eligibility_context: MatchEligibilityContext;
  matching_score?: number | null;
  matching_confidence?: MatchConfidence | null;
  advisory_warnings: string[];
  opportunity_understanding: OpportunityUnderstanding;
  concepts: ProjectConcept[];
  recommended_concept_id: string;
  differentiation: DifferentiationAnalysis[];
  technical_architecture: TechnicalArchitecture;
  mvp_definition: MvpDefinition;
  implementation_roadmap: ImplementationMilestone[];
  risk_register: RiskItem[];
  demo_and_submission: DemoSubmissionStrategy;
  traceability_matrix: RequirementCoverageItem[];
  generation_notes: string;
  calculated_at: string;
}

/**
 * Generates an evidence-grounded project strategy for the authenticated user.
 */
export async function generateOpportunityStrategy(
  idOrSlug: string,
  token?: string | null
): Promise<OpportunityStrategy> {
  if (isDemoMode()) {
    return demoGenerateStrategy(idOrSlug);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/opportunities/${encodeURIComponent(idOrSlug)}/strategy`;

  const res = await fetch(url, {
    method: "POST",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  return handleResponse<OpportunityStrategy>(res);
}

/**
 * Fetches the existing stored project strategy for the authenticated user on an opportunity.
 */
export async function fetchOpportunityStrategy(
  idOrSlug: string,
  token?: string | null
): Promise<OpportunityStrategy | null> {
  if (isDemoMode()) {
    return demoFetchStrategy(idOrSlug);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/opportunities/${encodeURIComponent(idOrSlug)}/strategy`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  if (res.status === 404) {
    return null;
  }

  return handleResponse<OpportunityStrategy>(res);
}

/**
 * Fetches a strategy run by its UUID.
 */
export async function fetchStrategyById(
  strategyId: string,
  token?: string | null
): Promise<OpportunityStrategy | null> {
  if (isDemoMode()) {
    return demoFetchStrategyById(strategyId);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/strategies/${encodeURIComponent(strategyId)}`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  if (res.status === 404) {
    return null;
  }

  return handleResponse<OpportunityStrategy>(res);
}

// -----------------------------------------------------------------------------
// Execution Workspace Models & API Client (Prompt 10)
// -----------------------------------------------------------------------------

export type PlanStatus =
  | "NOT_STARTED"
  | "IN_PROGRESS"
  | "BLOCKED"
  | "COMPLETED"
  | "ARCHIVED";

export type MilestoneStatus =
  | "NOT_STARTED"
  | "IN_PROGRESS"
  | "BLOCKED"
  | "COMPLETED";

export type TaskStatus =
  | "TODO"
  | "IN_PROGRESS"
  | "BLOCKED"
  | "COMPLETED";

export type TaskPriority = "LOW" | "MEDIUM" | "HIGH";

export interface ExecutionPlan {
  id: string;
  user_id: string;
  opportunity_id: string;
  strategy_run_id?: string | null;
  selected_concept_id?: string | null;
  title: string;
  description?: string | null;
  status: PlanStatus;
  start_date?: string | null;
  target_completion_date?: string | null;
  created_at: string;
  updated_at: string;
}

export interface ExecutionMilestone {
  id: string;
  execution_plan_id: string;
  title: string;
  description?: string | null;
  sequence_order: number;
  status: MilestoneStatus;
  target_date?: string | null;
  completed_at?: string | null;
  created_at: string;
  updated_at: string;
}

export interface ExecutionTask {
  id: string;
  execution_plan_id: string;
  milestone_id?: string | null;
  title: string;
  description?: string | null;
  sequence_order: number;
  status: TaskStatus;
  priority: TaskPriority;
  target_date?: string | null;
  notes?: string | null;
  reference_url?: string | null;
  completed_at?: string | null;
  created_at: string;
  updated_at: string;
}

export interface ExecutionMilestoneWithTasks {
  milestone: ExecutionMilestone;
  tasks: ExecutionTask[];
}

export interface ExecutionProgress {
  plan_id: string;
  total_tasks: number;
  completed_tasks: number;
  in_progress_tasks: number;
  blocked_tasks: number;
  todo_tasks: number;
  completion_percentage: number;
  total_milestones: number;
  completed_milestones: number;
  milestone_completion_percentage: number;
  is_empty_plan: boolean;
}

export interface ExecutionPlanDetail {
  plan: ExecutionPlan;
  milestones: ExecutionMilestoneWithTasks[];
  unassigned_tasks: ExecutionTask[];
  progress: ExecutionProgress;
  opportunity_title?: string | null;
  advisory_warnings: string[];
}

export interface CreateExecutionPlanRequest {
  selected_concept_id?: string | null;
  title?: string | null;
  description?: string | null;
  start_date?: string | null;
  target_completion_date?: string | null;
  initialize_from_strategy?: boolean;
}

export interface UpdateExecutionPlanRequest {
  title?: string;
  description?: string | null;
  status?: PlanStatus;
  start_date?: string | null;
  target_completion_date?: string | null;
  selected_concept_id?: string | null;
}

export interface CreateMilestoneRequest {
  title: string;
  description?: string | null;
  sequence_order?: number;
  target_date?: string | null;
}

export interface UpdateMilestoneRequest {
  title?: string;
  description?: string | null;
  sequence_order?: number;
  status?: MilestoneStatus;
  target_date?: string | null;
}

export interface CreateTaskRequest {
  milestone_id?: string | null;
  title: string;
  description?: string | null;
  sequence_order?: number;
  priority?: TaskPriority;
  target_date?: string | null;
  notes?: string | null;
  reference_url?: string | null;
}

export interface UpdateTaskRequest {
  milestone_id?: string | null;
  title?: string;
  description?: string | null;
  sequence_order?: number;
  status?: TaskStatus;
  priority?: TaskPriority;
  target_date?: string | null;
  notes?: string | null;
  reference_url?: string | null;
}

/**
 * Creates or initializes an execution plan from an opportunity and its strategy.
 */
export async function createOrInitializeExecutionPlan(
  oppIdOrSlug: string,
  payload: CreateExecutionPlanRequest,
  token?: string | null
): Promise<ExecutionPlanDetail> {
  if (isDemoMode()) {
    return demoCreateOrInitPlan(oppIdOrSlug, payload);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/opportunities/${encodeURIComponent(oppIdOrSlug)}/execution-plans`;

  const res = await fetch(url, {
    method: "POST",
    headers: buildHeaders(token),
    body: JSON.stringify(payload),
  });

  return handleResponse<ExecutionPlanDetail>(res);
}

/**
 * Retrieves the execution plan detail for a specific opportunity.
 */
export async function fetchOpportunityExecutionPlan(
  oppIdOrSlug: string,
  token?: string | null
): Promise<ExecutionPlanDetail | null> {
  if (isDemoMode()) {
    return demoFetchOpportunityPlan(oppIdOrSlug);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/opportunities/${encodeURIComponent(oppIdOrSlug)}/execution-plan`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  if (res.status === 404) {
    return null;
  }

  return handleResponse<ExecutionPlanDetail>(res);
}

/**
 * Fetches an execution plan detail by its UUID.
 */
export async function fetchExecutionPlanById(
  planId: string,
  token?: string | null
): Promise<ExecutionPlanDetail | null> {
  if (isDemoMode()) {
    return demoFetchPlanById(planId);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/execution-plans/${encodeURIComponent(planId)}`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  if (res.status === 404) {
    return null;
  }

  return handleResponse<ExecutionPlanDetail>(res);
}

/**
 * Fetches all execution plans for the current authenticated user.
 */
export async function fetchUserExecutionPlans(
  token?: string | null
): Promise<ExecutionPlan[]> {
  if (isDemoMode()) {
    return demoFetchUserPlans();
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/me/execution-plans`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  return handleResponse<ExecutionPlan[]>(res);
}

/**
 * Updates an execution plan's properties.
 */
export async function updateExecutionPlan(
  planId: string,
  payload: UpdateExecutionPlanRequest,
  token?: string | null
): Promise<ExecutionPlan> {
  if (isDemoMode()) {
    return demoUpdatePlan(planId, payload).plan;
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/execution-plans/${encodeURIComponent(planId)}`;

  const res = await fetch(url, {
    method: "PATCH",
    headers: buildHeaders(token),
    body: JSON.stringify(payload),
  });

  return handleResponse<ExecutionPlan>(res);
}

/**
 * Deletes an execution plan.
 */
export async function deleteExecutionPlan(
  planId: string,
  token?: string | null
): Promise<void> {
  if (isDemoMode()) {
    demoDeletePlan(planId);
    return;
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/execution-plans/${encodeURIComponent(planId)}`;

  const res = await fetch(url, {
    method: "DELETE",
    headers: buildHeaders(token),
  });

  return handleResponse<void>(res);
}

/**
 * Adds a new milestone to an execution plan.
 */
export async function createExecutionMilestone(
  planId: string,
  payload: CreateMilestoneRequest,
  token?: string | null
): Promise<ExecutionMilestone> {
  if (isDemoMode()) {
    return demoCreateMilestone(planId, payload);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/execution-plans/${encodeURIComponent(planId)}/milestones`;

  const res = await fetch(url, {
    method: "POST",
    headers: buildHeaders(token),
    body: JSON.stringify(payload),
  });

  return handleResponse<ExecutionMilestone>(res);
}

/**
 * Updates an execution milestone.
 */
export async function updateExecutionMilestone(
  milestoneId: string,
  payload: UpdateMilestoneRequest,
  token?: string | null
): Promise<ExecutionMilestone> {
  if (isDemoMode()) {
    return demoUpdateMilestone(milestoneId, payload);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/execution-milestones/${encodeURIComponent(milestoneId)}`;

  const res = await fetch(url, {
    method: "PATCH",
    headers: buildHeaders(token),
    body: JSON.stringify(payload),
  });

  return handleResponse<ExecutionMilestone>(res);
}

/**
 * Deletes an execution milestone.
 */
export async function deleteExecutionMilestone(
  milestoneId: string,
  token?: string | null
): Promise<void> {
  if (isDemoMode()) {
    demoDeleteMilestone(milestoneId);
    return;
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/execution-milestones/${encodeURIComponent(milestoneId)}`;

  const res = await fetch(url, {
    method: "DELETE",
    headers: buildHeaders(token),
  });

  return handleResponse<void>(res);
}

/**
 * Adds a new task to an execution plan.
 */
export async function createExecutionTask(
  planId: string,
  payload: CreateTaskRequest,
  token?: string | null
): Promise<ExecutionTask> {
  if (isDemoMode()) {
    return demoCreateTask(planId, payload);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/execution-plans/${encodeURIComponent(planId)}/tasks`;

  const res = await fetch(url, {
    method: "POST",
    headers: buildHeaders(token),
    body: JSON.stringify(payload),
  });

  return handleResponse<ExecutionTask>(res);
}

/**
 * Updates an execution task (status, priority, notes, reference URL, etc.).
 */
export async function updateExecutionTask(
  taskId: string,
  payload: UpdateTaskRequest,
  token?: string | null
): Promise<ExecutionTask> {
  if (isDemoMode()) {
    return demoUpdateTask(taskId, payload);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/execution-tasks/${encodeURIComponent(taskId)}`;

  const res = await fetch(url, {
    method: "PATCH",
    headers: buildHeaders(token),
    body: JSON.stringify(payload),
  });

  return handleResponse<ExecutionTask>(res);
}

/**
 * Deletes an execution task.
 */
export async function deleteExecutionTask(
  taskId: string,
  token?: string | null
): Promise<void> {
  if (isDemoMode()) {
    demoDeleteTask(taskId);
    return;
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/execution-tasks/${encodeURIComponent(taskId)}`;

  const res = await fetch(url, {
    method: "DELETE",
    headers: buildHeaders(token),
  });

  return handleResponse<void>(res);
}

/**
 * Retrieves deterministic progress metrics for an execution plan.
 */
export async function fetchExecutionProgress(
  planId: string,
  token?: string | null
): Promise<ExecutionProgress> {
  if (isDemoMode()) {
    return demoFetchProgress(planId);
  }
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/execution-plans/${encodeURIComponent(planId)}/progress`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  return handleResponse<ExecutionProgress>(res);
}
