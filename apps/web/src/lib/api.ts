// HackForge AI — Typed Opportunity API Client
// Standardized RFC 7807 error handling and typed query parameters.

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
  if (token) {
    headers["Authorization"] = `Bearer ${token}`;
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
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/me/saved-opportunities`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  return handleResponse<SavedOpportunityItem[]>(res);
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
  const base = getApiBaseUrl();
  const url = `${base}/api/v1/matches?limit=${limit}&offset=${offset}`;

  const res = await fetch(url, {
    method: "GET",
    headers: buildHeaders(token),
    cache: "no-store",
  });

  return handleResponse<OpportunityMatchScore[]>(res);
}
