# HackForge AI — API Contracts & Specifications

> **Status: DESIGNED (Pre-Implementation Specification)**  
> *Notice: This document specifies the RESTful API contracts, request/response schemas, and error structures. Endpoints are currently in the DESIGNED state.*

## 1. Global API Standards

- **Base URL:** `/api/v1`
- **Protocol:** HTTPS only
- **Data Format:** `application/json`
- **Error Standard:** RFC 7807 Problem Details for HTTP APIs
- **Authentication:** `Authorization: Bearer <Supabase_JWT>` header (validated server-side using deployment-specific signing mode; token `alg` header is never trusted to select verification algorithm)
- **CORS:** Origin validated via strict predicate function enforcing HTTPS, exact production domains, and authorized preview domain suffixes; wildcard origins (`*`) are prohibited
- **Correlation ID:** `x-request-id` header returned in all responses

### 1.1 Standard Error Format (RFC 7807)
```json
{
  "type": "https://hackforge.dev/errors/validation-failed",
  "title": "Validation Error",
  "status": 422,
  "detail": "Field 'country_code' must be a valid 2-letter ISO 3166-1 alpha-2 code.",
  "instance": "/api/v1/profile",
  "errors": [
    {
      "field": "country_code",
      "code": "invalid_country_code",
      "message": "Value 'USA' is invalid; expected 2-letter code e.g. 'US'"
    }
  ]
}
```

---

## 2. Endpoints Specification

### 2.1 System & Health

#### `GET /api/v1/health`
- **Auth:** Public
- **Description:** System health probe for orchestrators and load balancers.
- **Response `200 OK`:**
```json
{
  "status": "healthy",
  "version": "0.1.0",
  "database": "connected",
  "timestamp": "2026-11-24T18:40:00Z"
}
```

---

### 2.2 Opportunities

#### `GET /api/v1/opportunities`
- **Auth:** Public (optional Bearer token to include saved status and match scores)
- **Query Parameters:**
  - `page`: integer (default: 1, min: 1)
  - `per_page`: integer (default: 20, min: 1, max: 100)
  - `q`: string (search term across title, organization, and short description)
  - `category`: `hackathon` | `competition` | `fellowship` | `grant` | `developer_program` | `internship` | `other`
  - `format`: `online` | `in_person` | `hybrid`
  - `location`: string (partial match on `location_city` or `location_country_code`)
  - `remote`: boolean (`true` filters for `online` or `hybrid`; `false` filters for `in_person`)
  - `technology`: string (matches items within `technologies` text array)
  - `status`: `published` | `active` | `submission_closed` (public catalog rejects draft, cancelled, archived)
  - `sort`: `deadline_asc` | `deadline_desc` | `prize_desc` | `newest` | `featured` (default: `deadline_asc`)
  - `deadline_before`: RFC 3339 timestamp
  - `deadline_after`: RFC 3339 timestamp
- **Response `200 OK`:**
```json
{
  "data": [
    {
      "id": "c1f7b779-1bf4-4f68-98e3-0d5b4528148e",
      "slug": "kiroween-2026",
      "title": "Kiroween 2026: The Frankenstein Challenge",
      "organization_name": "Kiro Community",
      "short_description": "Build innovative systems resurrecting disconnected capabilities.",
      "format": "online",
      "total_prize_pool_usd": 50000.00,
      "submission_deadline_at": "2026-11-30T23:59:59Z",
      "status": "active",
      "confidence_score": 1.00,
      "verified_at": "2026-11-20T12:00:00Z",
      "is_saved": false,
      "match_score": 92.5
    }
  ],
  "pagination": {
    "page": 1,
    "page_size": 20,
    "total_records": 1,
    "total_pages": 1
  }
}
```

#### `GET /api/v1/opportunities/{id}`
- **Auth:** Public
- **Description:** Returns full opportunity details including official sources and atomic eligibility rules.
- **Response `200 OK`:**
```json
{
  "id": "c1f7b779-1bf4-4f68-98e3-0d5b4528148e",
  "slug": "kiroween-2026",
  "title": "Kiroween 2026: The Frankenstein Challenge",
  "organization_name": "Kiro Community",
  "full_description": "Comprehensive markdown description...",
  "format": "online",
  "total_prize_pool_usd": 50000.00,
  "submission_deadline_at": "2026-11-30T23:59:59Z",
  "event_start_at": "2026-11-01T00:00:00Z",
  "event_end_at": "2026-11-30T23:59:59Z",
  "confidence_score": 1.00,
  "verified_at": "2026-11-20T12:00:00Z",
  "verified_by": "Curator Lead",
  "sources": [
    {
      "id": "93a65492-cf60-4927-a065-b1a1c97a814a",
      "source_type": "official_rules",
      "canonical_url": "https://kiroween.dev/official-rules",
      "source_title": "Kiroween 2026 Official Rules & Eligibility",
      "retrieved_at": "2026-11-20T12:00:00Z"
    }
  ],
  "rules": [
    {
      "id": "b3e34b97-8d26-4d16-95ff-31295fc3a63e",
      "rule_category": "team_size",
      "rule_operator": "between",
      "expected_value": { "min": 1, "max": 4 },
      "is_mandatory": true,
      "description": "Teams must consist of 1 to 4 individuals.",
      "evidence": {
        "verbatim_text": "Participants may compete individually or in teams of up to 4 members.",
        "section_reference": "Section 3.2 - Team Composition",
        "confidence_level": "high"
      }
    }
  ]
}
```

#### `POST /api/v1/opportunities/{id}/save` (Alias: `POST /api/v1/me/saved-opportunities`)
- **Auth:** Authenticated User (`Authorization: Bearer <token>`)
- **Request Body:**
```json
{
  "opportunity_id": "c1f7b779-1bf4-4f68-98e3-0d5b4528148e",
  "notes": "Top target for Q4; allocate 20 hrs.",
  "priority": "high"
}
```
- **Response `201 Created`:**
```json
{
  "id": "aaaaaaaa-1111-4111-8111-111111111111",
  "user_id": "4a4e8d32-9b21-4bcf-a417-640702d733cb",
  "opportunity_id": "c1f7b779-1bf4-4f68-98e3-0d5b4528148e",
  "notes": "Top target for Q4; allocate 20 hrs.",
  "priority": "high",
  "created_at": "2026-11-27T19:00:00Z"
}
```

#### `GET /api/v1/me/saved-opportunities`
- **Auth:** Authenticated User
- **Response `200 OK`:** Returns array of saved opportunity items with joined summary cards.

#### `DELETE /api/v1/me/saved-opportunities/{opportunity_id}` (Alias: `DELETE /api/v1/opportunities/{id}/save`)
- **Auth:** Authenticated User
- **Response `204 No Content`**

---

### 2.2.1 Administrative Opportunity Curation

Administrative curation endpoints require server-side administrative authority (`app_metadata.role == 'admin'` in verified Supabase JWT). Regular authenticated students attempting these endpoints receive HTTP `403 Forbidden`.

#### `POST /api/v1/admin/opportunities`
- **Auth:** Admin (`AdminUser`)
- **Request Body:** `CreateOpportunityRequest` (title, organization_name, format, category, website_url, application_url, dates, status, technologies, etc.)
- **Response `201 Created`:** Returns full created `Opportunity` entity.

#### `POST /api/v1/admin/opportunities/{id}/publish`
- **Auth:** Admin (`AdminUser`)
- **Description:** Transitions opportunity status to `published` and sets `published_at = NOW()` if not previously set.
- **Response `200 OK`:** Returns updated `Opportunity`.

#### `POST /api/v1/admin/opportunities/{id}/archive`
- **Auth:** Admin (`AdminUser`)
- **Description:** Transitions opportunity status to `archived`, safely removing it from the public catalog.
- **Response `200 OK`:** Returns updated `Opportunity`.

#### `POST /api/v1/admin/opportunities/{id}/sources`
- **Auth:** Admin (`AdminUser`)
- **Request Body:** `CreateSourceRequest` (`source_type`, `canonical_url`, `source_title`, `source_publisher`, `verification_status`, `notes`)
- **Response `201 Created`:** Returns created `OpportunitySource`.

#### `POST /api/v1/admin/opportunities/{id}/evidence`
- **Auth:** Admin (`AdminUser`)
- **Request Body:** `CreateEvidenceRequest` (`source_id`, `eligibility_rule_id`, `verbatim_text`, `section_reference`, `confidence_level`)
- **Response `201 Created`:** Returns created `RequirementEvidence`.

---

### 2.3 User Profile Management

Protected endpoints require a valid Supabase JWT in the `Authorization: Bearer <token>` header. Request identity cannot be spoofed via client headers, query parameters, or body payloads. Both `/api/v1/me` (canonical) and `/api/v1/profile` (alias) are supported.

#### `GET /api/v1/me` (Alias: `GET /api/v1/profile`)
- **Auth:** `Authorization: Bearer <jwt>`
- **Response `200 OK`:**
```json
{
  "user_id": "4a4e8d32-9b21-4bcf-a417-640702d733cb",
  "full_name": "Maya Lin",
  "country_code": "US",
  "residence_region": "California",
  "birth_date": "2001-04-15",
  "is_student": true,
  "academic_institution": "State University",
  "graduation_year": 2027,
  "degree_level": "undergraduate",
  "skills": ["Rust", "TypeScript", "PostgreSQL", "Next.js"],
  "primary_technologies": ["Axum", "React", "Tokio"],
  "experience_level": "advanced",
  "available_hours_per_week": 25,
  "portfolio_url": "https://mayalin.dev",
  "github_handle": "mayalin",
  "created_at": "2026-11-20T10:00:00Z",
  "updated_at": "2026-11-26T18:00:00Z"
}
```
- **Error `401 Unauthorized`:** Token missing, expired, malformed, or signature invalid.
- **Error `404 Not Found`:** Profile does not exist yet (user has not completed onboarding).

#### `PATCH /api/v1/me` (Alias: `PATCH /api/v1/profile`)
- **Auth:** `Authorization: Bearer <jwt>`
- **Description:** Partially updates permitted user profile fields.
- **Request Body (Partial):**
```json
{
  "skills": ["Rust", "PostgreSQL", "Docker", "WebAssembly"],
  "available_hours_per_week": 30,
  "experience_level": "expert"
}
```
- **Validation Rules & Hardening:**
  - `#[serde(deny_unknown_fields)]`: unexpected/forbidden fields (e.g., `user_id`, `role`, `id`) are strictly rejected.
  - Empty body `{}` is strictly rejected with 422 Unprocessable Entity ("At least one field must be provided").
  - `full_name`: 1..=100 characters; ASCII/Unicode control characters are strictly rejected.
  - `residence_region` & `academic_institution`: optional strings, max 100 characters.
  - `country_code`: exactly 2 uppercase letters (ISO 3166-1 alpha-2).
  - `birth_date`: ISO 8601 date, user must be $\ge 13$ and $\le 120$ years old.
  - `graduation_year`: integer between 1950 and 2100.
  - `available_hours_per_week`: integer between 0 and 120.
  - `skills` & `primary_technologies`: array of 0..=50 strings, each 1..=50 characters.
  - `portfolio_url`: valid `http://` or `https://` URI (max 500 chars). Dangerous schemes (`javascript:`, `data:`, `vbscript:`, `file:`) are strictly rejected.
  - `github_handle`: valid GitHub username (1..=39 alphanumeric/hyphen characters, cannot start or end with hyphen).
- **Response `200 OK`:** Updated profile JSON.
- **Error `422 Unprocessable Entity`:** Validation failure with RFC 7807 problem details.

#### `PUT /api/v1/me` (Alias: `PUT /api/v1/profile`)
- **Auth:** `Authorization: Bearer <jwt>`
- **Description:** Creates or fully replaces the caller's profile.
- **Request Body:** Full `CreateProfileRequest` schema.
- **Response `200 OK`** or **`201 Created`**

---

### 2.4 Eligibility Engine

#### `POST /api/v1/opportunities/{id}/evaluate`
- **Auth:** Authenticated User
- **Description:** Runs the deterministic eligibility engine against the caller's profile.
- **Response `200 OK`:**
```json
{
  "opportunity_id": "c1f7b779-1bf4-4f68-98e3-0d5b4528148e",
  "status": "ELIGIBLE",
  "summary_reason": "All 4 mandatory requirements verified against profile.",
  "evaluated_at": "2026-11-24T18:42:00Z",
  "findings": [
    {
      "rule_id": "b3e34b97-8d26-4d16-95ff-31295fc3a63e",
      "category": "team_size",
      "status": "PASS",
      "evaluated_attribute": "Solo participant (size 1)",
      "message": "Team size 1 falls within allowed range [1, 4].",
      "citation": "Section 3.2 - Team Composition"
    },
    {
      "rule_id": "e8a93b41-2a13-4c99-b1d5-911248a313df",
      "category": "country_restriction",
      "status": "PASS",
      "evaluated_attribute": "Country code: US",
      "message": "User country is permitted under general eligibility criteria.",
      "citation": "Section 2.1 - Jurisdictional Terms"
    }
  ]
}
```

*Note on Missing Data:* If `birth_date` or `country_code` is missing/null, status returns `NEEDS_VERIFICATION` with status `MISSING_PROFILE_DATA`.

---

### 2.5 Matching Engine

#### `POST /api/v1/matches/rank`
- **Auth:** Authenticated User
- **Request Body:**
```json
{
  "opportunity_ids": ["c1f7b779-1bf4-4f68-98e3-0d5b4528148e"]
}
```
- **Response `200 OK`:**
```json
{
  "rankings": [
    {
      "opportunity_id": "c1f7b779-1bf4-4f68-98e3-0d5b4528148e",
      "overall_score": 88.5,
      "eligibility_status": "ELIGIBLE",
      "breakdown": {
        "skills_alignment": { "score": 90.0, "weight": 0.35, "matched_skills": ["Rust", "TypeScript"] },
        "eligibility_multiplier": { "score": 100.0, "weight": 0.25, "status": "ELIGIBLE" },
        "time_compatibility": { "score": 80.0, "weight": 0.20, "available_vs_required": "25h / 20h" },
        "portfolio_fit": { "score": 85.0, "weight": 0.20, "matched_domains": ["Developer Tooling", "AI Systems"] }
      }
    }
  ]
}
```

---

### 2.6 Strategy Intelligence & Workspace

#### `POST /api/v1/projects/{id}/strategy/generate`
- **Auth:** Authenticated User (Project Owner)
- **Description:** Triggers backend AI blueprint generation with automatic deterministic fallback.
- **Response `200 OK`:**
```json
{
  "project_id": "5e138a0b-d249-4402-9993-9c84918e7d23",
  "generation_source": "gemini_ai",
  "concept_summary": "Evidence-first hackathon intelligence platform combining deterministic rule evaluation with explainable matching.",
  "target_tracks": ["Best Developer Tool", "Frankenstein Innovation Track"],
  "differentiation_points": [
    "Deterministic Rust 3-state eligibility vs hallucinated chat answers",
    "Evidence citations linked directly to verified rulebook sections",
    "End-to-end milestone and submission checklist workspace"
  ],
  "recommended_tech_stack": {
    "frontend": ["Next.js App Router", "Tailwind CSS", "shadcn/ui"],
    "backend": ["Rust Axum", "Tokio", "SQLx"],
    "database": ["PostgreSQL 16+", "Supabase RLS"]
  },
  "mvp_scope_definition": {
    "must_have": ["Directory", "Deterministic eligibility engine", "Checklist"],
    "differentiating": ["Explainable match scoring breakdown", "Evidence viewer"],
    "post_hackathon": ["Automated multi-portal scraping", "Team voice chat"]
  }
}
```

#### `PUT /api/v1/projects/{id}/checklists/{item_key}`
- **Auth:** Authenticated User (Project Owner)
- **Request Body:**
```json
{
  "is_verified": true,
  "notes": "Verified public repo contains MIT license and reproducible README instructions."
}
```
- **Response `200 OK`**
```json
{
  "item_key": "public_repo_license",
  "is_verified": true,
  "updated_at": "2026-11-24T18:43:00Z"
}
```

---

### 2.7 Deterministic Eligibility Assessment Endpoints (Prompt 06 & 06.1)

#### `POST /api/v1/opportunities/{id}/eligibility-assessment`
- **Auth:** Authenticated User (Bearer JWT with `role = "authenticated"`)
- **Description:** Runs a deterministic, evidence-backed eligibility evaluation comparing the authenticated user's profile against the opportunity's rules. Stores the result in `public.eligibility_assessments` (upserting on `(user_id, opportunity_id)`).
- **Critical Invariants:**
  1. **Evidence Integrity & Freshness Policy:** Missing, stale (>180 days default), low-confidence, or rejected source evidence can never substantiate an `ELIGIBLE` result on a mandatory rule. Such rules are downgraded to `NEEDS_MANUAL_REVIEW`, preventing false passes and requiring manual verification.
  2. **Mandatory vs. Optional Precedence:**
     - Mandatory `NOT_SATISFIED` $\to$ `INELIGIBLE`.
     - Mandatory `UNKNOWN` or `NEEDS_MANUAL_REVIEW` $\to$ `NEEDS_VERIFICATION`.
     - All mandatory criteria satisfied with verified fresh evidence $\to$ `ELIGIBLE`.
     - Optional rule failures/unknowns do **not** disqualify an applicant when all mandatory criteria pass; they are recorded as non-blocking informational findings.
  3. **Privacy-Preserving Snapshot:** Assessments store an anonymized `PrivacyProfileSnapshot` containing only evaluation-critical attributes (`country_code`, `derived_age_years`, `is_student`, `graduation_year`, `degree_level`, `experience_level`, `evaluated_skill_count`). Raw PII (full name, exact birth date, academic institution name, portfolio URL, GitHub handle) is strictly excluded from persistent assessment snapshots.
  4. **Team-Size Individual Omission:** Individual competitor evaluations always evaluate team-size rules as `UNKNOWN` with an explicit reason noting that team composition is verified upon team registration.
- **Response `200 OK`:**
```json
{
  "id": "e1111111-1111-4111-8111-111111111111",
  "user_id": "11111111-1111-4111-8111-111111111111",
  "opportunity_id": "c1f7b779-1bf4-4f68-98e3-0d5b4528148e",
  "status": "ELIGIBLE",
  "summary_reason": "Eligible: Competitor satisfies all verified mandatory eligibility requirements.",
  "detailed_findings": [
    {
      "rule_id": "b3e34b97-8d26-4d16-95ff-31295fc3a63e",
      "rule_category": "team_size",
      "description": "Teams must consist of 1 to 4 individuals.",
      "is_mandatory": true,
      "outcome": "UNKNOWN",
      "reason": "Team size context is not specified in individual competitor profile; verify team composition upon registration.",
      "missing_fields": ["team_size"],
      "evidence": [
        {
          "evidence_id": "e5c6b7a8-1234-4567-89ab-cdef01234567",
          "source_id": "a1b2c3d4-1234-4567-89ab-cdef01234567",
          "source_url": "https://hackmit.org/rules",
          "source_title": "HackMIT Official Participation Guide",
          "source_verification_status": "verified",
          "verbatim_text": "Teams may consist of up to 4 students.",
          "section_reference": "Section 3.1 - Team Formations",
          "confidence_level": "high",
          "verified_at": "2026-11-27T00:00:00Z"
        }
      ],
      "has_evidence": true,
      "evidence_status": "VERIFIED_FRESH"
    }
  ],
  "evaluated_at": "2026-11-28T15:50:00Z",
  "profile_snapshot": {
    "country_code": "US",
    "derived_age_years": 26,
    "is_student": true,
    "graduation_year": 2026,
    "degree_level": "undergraduate",
    "experience_level": "intermediate",
    "evaluated_skill_count": 5
  }
}
```
- **Response `404 Not Found` (RFC 7807):** Opportunity does not exist or is not public.
- **Response `422 Unprocessable Entity` (RFC 7807):** Profile has not yet been created for this user.

#### `GET /api/v1/opportunities/{id}/eligibility-assessment`
- **Auth:** Authenticated User
- **Description:** Retrieves the latest persisted eligibility assessment for the authenticated user on this opportunity.
- **Response `200 OK`:** Assessment object as above.
- **Response `404 Not Found`:** No assessment has been run yet for this opportunity.

---

### 2.8 Explainable Opportunity Matching Endpoints (Prompt 07 & 07.1)

#### `POST /api/v1/opportunities/{id}/match`
- **Auth:** Authenticated User (Bearer JWT with `role = "authenticated"`)
- **Description:** Evaluates the authenticated user's profile against the opportunity across 5 transparent dimensions: Skills Overlap (30%), Technology Overlap (25%), Experience-Level Fit (15%), Available-Time Fit (15%), and Context/Preference Fit (15%). Stores or updates the resulting score in `public.match_scores`.
- **Critical Invariants (Engine v1.1.0):**
  - **Eligibility Separation:** Eligibility determines whether a user *can* participate; matching determines how well the opportunity *fits*. Matching never overrides eligibility.
  - **Missing-Data Semantics:** Each factor breakdown contains an explicit `status` (`AVAILABLE`, `UNKNOWN_PROFILE_DATA`, `UNKNOWN_OPPORTUNITY_DATA`, `NOT_APPLICABLE`). Unknown data is never silently treated as known zero or perfect match.
  - **Defensible Dimensions:** Category-based experience baselines and duration-based hour estimates are prohibited; explicit rules are mandatory. Dimension 5 (Context Fit) is deactivated (`NOT_APPLICABLE`) to eliminate double-counting of eligibility rules and URL count inflation.
  - **Mathematical Normalization:** Score is normalized across available factor weights: $\text{overall\_score} = \text{round}\left(\frac{\sum_{\text{Available}} \text{EarnedPoints}}{\sum_{\text{Available}} \text{Weight}} \times 100\right)$ when covered weight $> 0$.
  - **Coverage & Confidence Thresholds:** High ($\ge 70\%$), Medium ($40\text{--}69\%$), Low ($< 40\%$).
  - **Actionability Gating:** `is_actionable = false` whenever:
    1. `eligibility_status IN ('INELIGIBLE', 'NEEDS_VERIFICATION', 'NOT_ASSESSED')`, or
    2. `coverage_percentage < 40%` (insufficient data).
- **Response `200 OK`:**
```json
{
  "id": "f2222222-2222-4222-8222-222222222222",
  "user_id": "11111111-1111-4111-8111-111111111111",
  "opportunity_id": "c1f7b779-1bf4-4f68-98e3-0d5b4528148e",
  "overall_score": 92,
  "coverage_percentage": 70,
  "confidence": "HIGH",
  "eligibility_status": "ELIGIBLE",
  "is_actionable": true,
  "action_recommendation": "EXCELLENT FIT: Your technical stack and skills strongly align with verified opportunity requirements. Recommended for participation.",
  "factor_breakdowns": [
    {
      "factor_id": "skills_overlap",
      "factor_name": "Skills Overlap",
      "weight": 30,
      "earned_points": 30,
      "max_points": 30,
      "is_available": true,
      "status": "AVAILABLE",
      "explanation": "Complete skill match (2 of 2 matched): rust, systems architecture.",
      "matched_items": ["rust", "systems architecture"],
      "missing_items": [],
      "unavailable_reason": null
    },
    {
      "factor_id": "technology_overlap",
      "factor_name": "Technology Overlap",
      "weight": 25,
      "earned_points": 20,
      "max_points": 25,
      "is_available": true,
      "status": "AVAILABLE",
      "explanation": "Stack overlap of 4/5: matched docker, next.js, postgresql, rust; opportunity also utilizes axum.",
      "matched_items": ["docker", "next.js", "postgresql", "rust"],
      "missing_items": ["axum"],
      "unavailable_reason": null
    },
    {
      "factor_id": "experience_level_fit",
      "factor_name": "Experience-Level Fit",
      "weight": 15,
      "earned_points": 15,
      "max_points": 15,
      "is_available": true,
      "status": "AVAILABLE",
      "explanation": "Strong qualification: Competitor level Expert comfortably meets and exceeds organizer target level (Senior).",
      "matched_items": ["user_level: Expert"],
      "missing_items": [],
      "unavailable_reason": null
    },
    {
      "factor_id": "available_time_fit",
      "factor_name": "Available-Time Fit",
      "weight": 15,
      "earned_points": 0,
      "max_points": 15,
      "is_available": false,
      "status": "UNKNOWN_OPPORTUNITY_DATA",
      "explanation": "Opportunity does not specify an explicit weekly hour commitment requirement (unproven duration estimates are prohibited).",
      "matched_items": ["available: 25h/week"],
      "missing_items": [],
      "unavailable_reason": "No explicit weekly time commitment specified by opportunity organizer."
    },
    {
      "factor_id": "context_fit",
      "factor_name": "Opportunity Preference & Context Fit",
      "weight": 15,
      "earned_points": 0,
      "max_points": 15,
      "is_available": false,
      "status": "NOT_APPLICABLE",
      "explanation": "Dimension is currently deactivated to eliminate double-counting of eligibility rules (country restrictions, format attendance, student status) and unverified URL counts.",
      "matched_items": [],
      "missing_items": [],
      "unavailable_reason": "Deactivated to prevent eligibility double-counting and unverified profile link inflation."
    }
  ],
  "strongest_factors": [
    "Skills Overlap",
    "Technology Overlap",
    "Experience-Level Fit"
  ],
  "weakest_factors": [],
  "missing_skills": [],
  "missing_technologies": ["axum"],
  "improvement_recommendations": [
    "Build or document projects utilizing the core stack: axum."
  ],
  "calculated_at": "2026-11-28T22:30:00Z",
  "algorithm_version": "1.1.0"
}
```
```
- **Response `404 Not Found` (RFC 7807):** Opportunity does not exist or is not visible.
- **Response `422 Unprocessable Entity` (RFC 7807):** Profile has not yet been configured.

#### `GET /api/v1/opportunities/{id}/match`
- **Auth:** Authenticated User
- **Description:** Retrieves the latest stored match score for the authenticated user on this opportunity.
- **Response `200 OK`:** Match score object as above.
- **Response `404 Not Found`:** No match evaluation has been run yet for this opportunity.

#### `GET /api/v1/matches`
- **Auth:** Authenticated User
- **Query Parameters:** `limit` (int, default 20, max 100), `offset` (int, default 0).
- **Description:** Returns the authenticated user's ranked opportunity match scores, ordered by `overall_score DESC, calculated_at DESC`.
- **Response `200 OK`:** Array of `OpportunityMatchScore` objects.

---

### 2.9 Evidence-Grounded Strategy Intelligence Endpoints (Prompt 08)

#### `POST /api/v1/opportunities/{id}/strategy`
- **Auth:** Authenticated User (Bearer JWT with `role = "authenticated"`)
- **Description:** Synthesizes an evidence-backed project strategy tailored to verified opportunity requirements. Prioritizes feasibility, differentiation, and compliance over speculative complexity.
- **Invariants:**
  - **Eligibility Gate:** If eligibility is `INELIGIBLE`, `NEEDS_VERIFICATION`, or `NOT_ASSESSED`, `is_actionable = false` with prominent advisory warnings.
  - **Generation Modes:** `DETERMINISTIC` (pure domain synthesis), `AI_ASSISTED` (server-side Gemini enriched), `AI_FALLBACK` (graceful fallback on AI error/timeout).
  - **Traceability:** 100% of opportunity requirements are mapped to proposed project features with source/evidence citations.
- **Response `200 OK`:**
```json
{
  "id": "e3333333-3333-4333-8333-333333333333",
  "user_id": "11111111-1111-4111-8111-111111111111",
  "opportunity_id": "c1f7b779-1bf4-4f68-98e3-0d5b4528148e",
  "generation_mode": "DETERMINISTIC",
  "algorithm_version": "1.0.0",
  "is_actionable": true,
  "eligibility_context": "ELIGIBLE",
  "matching_score": 92,
  "matching_confidence": "HIGH",
  "advisory_warnings": [],
  "opportunity_understanding": {
    "title": "Systems Innovation Hackathon 2026",
    "category": "hackathon",
    "organizer": "Systems Collective",
    "core_challenge": "Build robust low-level systems with verified type-safety.",
    "deliverables": [
      "Public Git repository containing readable source code, build scripts, and documentation.",
      "Demonstration video (2-3 minutes) showcasing a functional end-to-end user journey."
    ],
    "explicit_technologies": ["Rust", "PostgreSQL", "Docker"],
    "eligibility_constraints": ["Must demonstrate Rust programming proficiency"],
    "submission_requirements": ["Submission must be finalized before the deadline."],
    "judging_criteria": ["Technical execution, code quality, and verifiable working functionality."],
    "deadlines": ["Submission Deadline: 2026-12-15 23:59 UTC"],
    "extracted_requirements": [
      {
        "rule_id": "r1111111-1111-4111-8111-111111111111",
        "evidence_id": "e1111111-1111-4111-8111-111111111111",
        "source_id": "s1111111-1111-4111-8111-111111111111",
        "category": "skill_technology",
        "statement": "Must demonstrate Rust programming proficiency",
        "provenance": "VERIFIED_ORGANIZER",
        "source_url": "https://systemsinnovation.dev/rules"
      }
    ]
  },
  "concepts": [
    {
      "id": "concept-1",
      "name": "Systems Innovation Nexus: Automated Verification Suite",
      "pitch": "A robust, deterministic verification engine designed to address low-level systems with zero unverified claims.",
      "problem_statement": "Competitors suffer from fragile pipelines and ambiguous constraints.",
      "target_user": "Engineers and evaluators seeking reliable automated verification.",
      "proposed_solution": "A high-assurance pipeline that audits input integrity and outputs verifiable audit trails.",
      "core_workflow": [
        "User submits project artifacts via authenticated API.",
        "Engine evaluates strict deterministic rules.",
        "Outputs transparent verification report."
      ],
      "fit_rationale": "Directly tackles core hackathon requirements with rigorous technical depth.",
      "differentiator": "Proposed advantage: Deterministic mathematical verification rather than speculative probabilistic scoring.",
      "technical_challenge": "Enforcing strict type safety and sub-millisecond rule evaluation.",
      "feasibility_assessment": "High feasibility: Well-bounded scope leveraging team's core technical proficiencies.",
      "addressed_requirements": ["Must demonstrate Rust programming proficiency"],
      "validation_assumptions": ["Organizers prioritize measurable correctness over decorative UI."]
    }
  ],
  "recommended_concept_id": "concept-1",
  "differentiation": [
    {
      "concept_id": "concept-1",
      "conventional_aspects": ["Standard web API endpoints and relational persistence."],
      "distinctive_aspects": ["Potential differentiator: Zero black-box AI guessing—every finding is cited with provenance."],
      "evidence_basis": ["Supported by verified rules and strict type-safe domain constraints."],
      "competing_approaches": ["Generic LLM wrappers that produce hallucinated summaries."],
      "unknown_factors": ["Organizer openness to CLI/API demonstrations vs visual presentations."]
    }
  ],
  "technical_architecture": {
    "recommended_concept_id": "concept-1",
    "frontend": "Next.js 15 (React 19, TypeScript, Tailwind CSS) for a clean, accessible editorial UI.",
    "backend": "Rust (Axum 0.7, Tokio, SQLx) for type-safe, sub-millisecond deterministic processing.",
    "database": "PostgreSQL 16 with Row-Level Security (RLS) for rock-solid multi-tenant data isolation.",
    "ai_model": null,
    "external_integrations": ["Target platform APIs", "GitHub API"],
    "data_flow": ["Client request -> JWT verification -> Domain engine -> RLS persistence"],
    "modules": [
      {
        "name": "Core Domain Engine",
        "responsibility": "Pure deterministic business logic and rule evaluations.",
        "technologies": ["Rust"]
      }
    ],
    "security_considerations": ["Strict server-side JWT verification", "PostgreSQL RLS on all tables"],
    "deployment_considerations": ["Stateless container backend", "Static/SSR edge frontend"]
  },
  "mvp_definition": {
    "core_journey": "Input artifacts -> Audit against rules -> Verifiable compliance report",
    "must_build": [
      {
        "id": "feat-1",
        "title": "Rule-Based Verification Pipeline",
        "description": "Deterministic evaluation of input artifacts against verified organizer requirements.",
        "addressed_rule_id": "r1111111-1111-4111-8111-111111111111",
        "is_essential": true
      }
    ],
    "should_build": [],
    "could_build": [],
    "explicitly_deferred": ["Multi-user collaboration", "Payment billing"],
    "must_work_live": ["End-to-end rule evaluation producing exact reproducible findings"],
    "acceptable_mocks": ["Sample evaluation fixtures with clearly labelled mock annotations"],
    "unacceptable_mocks": ["Faked hardcoded results screens"]
  },
  "implementation_roadmap": [
    {
      "id": "ms-1",
      "name": "Phase 1: Domain Models & Rule Schemas",
      "phase": "Foundation",
      "objective": "Establish strict domain contracts and database migrations.",
      "tasks": ["Define domain entities", "Author SQL migrations with RLS"],
      "dependencies": ["Opportunity requirements specification"],
      "deliverables": ["Working database schema", "Tested domain models"],
      "acceptance_criteria": ["Database migrations apply cleanly with 0 errors"],
      "estimated_effort_range": "4-6 hours (estimated)",
      "risks": ["Unclear organizer rule definitions requiring schema rework."],
      "verification_method": "Automated database migration and test runner suite."
    }
  ],
  "risk_register": [
    {
      "category": "Timeline & Execution",
      "description": "Scope creep could compromise final submission readiness.",
      "severity": "HIGH",
      "likelihood": "MEDIUM",
      "mitigation": "Strictly adhere to Must-Build MVP features.",
      "validation_action": "Conduct mid-point review against Phase 2 milestones."
    }
  ],
  "demo_and_submission": {
    "demo_narrative": "1. Hook (0:00-0:30) -> 2. Live Solution (0:30-1:45) -> 3. Architecture (1:45-2:30) -> 4. Conclusion (2:30-3:00)",
    "key_journey": "Artifact input -> Rule evaluation -> Audit report",
    "must_work_live": ["End-to-end execution of primary workflow"],
    "sample_data_features": ["Sample evaluation fixtures"],
    "evidence_to_collect": ["Screenshots", "Terminal test logs", "Lighthouse audit"],
    "required_artifacts": ["Public GitHub repository", "Live deployment URL", "2-3 minute demo video"],
    "submission_checklist": [
      {
        "item_key": "chk_repo",
        "label": "Public Repository Link",
        "is_mandatory": true,
        "source_rule_id": null,
        "verification_guidance": "Ensure repository is set to Public with clean commit history."
      }
    ]
  },
  "traceability_matrix": [
    {
      "rule_id": "r1111111-1111-4111-8111-111111111111",
      "category": "skill_technology",
      "requirement_description": "Must demonstrate Rust programming proficiency",
      "proposed_feature": "Rule-Based Verification Pipeline",
      "source_or_evidence_reference": "Source: Official Guidelines (https://systemsinnovation.dev/rules)",
      "coverage_status": "ADDRESSED",
      "notes": "Fully incorporated into MVP core feature."
    }
  ],
  "generation_notes": "Strategy generated via HackForge deterministic rules engine using verified opportunity records.",
  "calculated_at": "2026-11-29T11:45:00Z"
}
```

#### `GET /api/v1/opportunities/{id}/strategy`
- **Auth:** Authenticated User
- **Description:** Retrieves the latest stored project strategy for the authenticated user on this opportunity.
- **Response `200 OK`:** OpportunityStrategy object as above.
- **Response `404 Not Found`:** No strategy generated yet.

#### `GET /api/v1/strategies/{id}`
- **Auth:** Authenticated User
- **Description:** Retrieves a specific strategy run by its UUID for the authenticated user.
- **Response `200 OK`:** OpportunityStrategy object.
- **Response `404 Not Found`:** Strategy run not found or access denied.

---

### 2.10 Execution Workspace Endpoints (Prompt 10)

#### `POST /api/v1/opportunities/{id}/execution-plans`
- **Auth:** Authenticated User (Bearer JWT)
- **Description:** Idempotently creates or initializes an execution plan for the opportunity. Request validation (including `selected_concept_id` validation) executes *before* the idempotent return so invalid requests are never masked by an existing plan. If a plan already exists for `(user, opportunity)`, returns the existing plan without changing its title, status, selected concept, milestones, tasks, or progress (`200 OK`).
- **Concept Validation Rules:**
  - `selected_concept_id: null` (omitted): Permitted both with and without a strategy run (defaults to `recommended_concept_id` if a strategy exists).
  - `selected_concept_id: "<id>"` with an existing strategy run for `(user, opportunity)`: Accepted only if `<id>` exists in `strategy.concepts`; unknown or cross-opportunity concept IDs are rejected with `400 Bad Request`.
  - `selected_concept_id: "<id>"` without an existing strategy run for `(user, opportunity)`: Rejected with `400 Bad Request` (manual plans must omit `selected_concept_id`).
- **Request Body:**
```json
{
  "selected_concept_id": "concept-1",
  "title": "Custom Project Plan",
  "description": "Sprint plan for upcoming submission",
  "start_date": "2026-12-01",
  "target_completion_date": "2026-12-15",
  "initialize_from_strategy": true
}
```
- **Response `201 Created`:** Complete `ExecutionPlanDetail` on initial creation with plan, grouped milestones, tasks, and deterministic progress.
- **Response `200 OK`:** Complete `ExecutionPlanDetail` returned idempotently if plan already existed.
- **Response `400 Bad Request`:** Validation failure (e.g. invalid date order, empty title, `selected_concept_id` not found in associated strategy run, or `selected_concept_id` supplied without a strategy run).

#### `GET /api/v1/opportunities/{id}/execution-plan`
- **Auth:** Authenticated User
- **Description:** Retrieves the active execution plan detail for the given opportunity.
- **Response `200 OK`:** `ExecutionPlanDetail`.
- **Response `404 Not Found`:** No plan initialized yet.

#### `GET /api/v1/me/execution-plans`
- **Auth:** Authenticated User
- **Description:** Lists all execution plans belonging to the authenticated user.
- **Response `200 OK`:** Array of `ExecutionPlan` objects.

#### `GET /api/v1/execution-plans/{id}`
- **Auth:** Authenticated User
- **Description:** Retrieves the complete execution plan detail by plan UUID.
- **Response `200 OK`:** `ExecutionPlanDetail`.

#### `PATCH /api/v1/execution-plans/{id}`
- **Auth:** Authenticated User
- **Description:** Partially updates plan status, title, dates, or concept.
- **Request Body:** `UpdateExecutionPlanRequest` (e.g. `{"status": "IN_PROGRESS"}`).
- **Response `200 OK`:** Updated `ExecutionPlan`.

#### `DELETE /api/v1/execution-plans/{id}`
- **Auth:** Authenticated User
- **Description:** Deletes the plan and cascades to all child milestones and tasks.
- **Response `204 No Content`:** Successfully deleted.

#### `POST /api/v1/execution-plans/{id}/milestones`
- **Auth:** Authenticated User
- **Description:** Adds a new milestone to the plan.
- **Response `201 Created`:** Created `ExecutionMilestone`.

#### `PATCH /api/v1/execution-milestones/{id}`
- **Auth:** Authenticated User
- **Description:** Partially updates milestone status, title, target date, or sequence order.
- **Response `200 OK`:** Updated `ExecutionMilestone`.

#### `DELETE /api/v1/execution-milestones/{id}`
- **Auth:** Authenticated User
- **Description:** Deletes the milestone.
- **Response `204 No Content`:** Successfully deleted.

#### `POST /api/v1/execution-plans/{id}/tasks`
- **Auth:** Authenticated User
- **Description:** Creates an actionable task or checklist item in the plan.
- **Response `201 Created`:** Created `ExecutionTask`.

#### `PATCH /api/v1/execution-tasks/{id}`
- **Auth:** Authenticated User
- **Description:** Updates task status (`TODO`, `IN_PROGRESS`, `BLOCKED`, `COMPLETED`), priority, notes, or reference URL.
- **Response `200 OK`:** Updated `ExecutionTask`.

#### `DELETE /api/v1/execution-tasks/{id}`
- **Auth:** Authenticated User
- **Description:** Deletes the task.
- **Response `204 No Content`:** Successfully deleted.

#### `GET /api/v1/execution-plans/{id}/progress`
- **Auth:** Authenticated User
- **Description:** Returns deterministic progress calculations.
- **Response `200 OK`:**
```json
{
  "plan_id": "p1111111-1111-4111-8111-111111111111",
  "total_tasks": 12,
  "completed_tasks": 4,
  "in_progress_tasks": 2,
  "blocked_tasks": 0,
  "todo_tasks": 6,
  "completion_percentage": 33.3,
  "total_milestones": 3,
  "completed_milestones": 1,
  "milestone_completion_percentage": 33.3,
  "is_empty_plan": false
}
```

