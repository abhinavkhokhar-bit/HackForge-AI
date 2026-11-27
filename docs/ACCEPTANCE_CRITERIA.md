# HackForge AI — Measurable Acceptance Criteria & Verification Gates

> **Status: PARTIALLY VERIFIED (Prompt 03 Foundation)**  
> *Notice: Frontend typecheck/linting and database RLS/least-privilege gates are TESTED and passed. Native Rust checks on Windows remain BLOCKED by Windows Smart App Control (`os error 4551`). Higher-level application gates remain DESIGNED.*

---

## 1. Overview & Definition of Done

### 1.1 Status Lifecycle Standard
Every capability within HackForge AI follows a strict progression:
- **DESIGNED:** Architecture, schema, contracts, and algorithms are fully specified in documentation.
- **IMPLEMENTED:** Application source code exists in the workspace repository.
- **TESTED:** Automated test suites verifying the functionality have been executed and observed to pass with exit code `0`.
- **BLOCKED:** Verification could not execute due to a documented host/environment security constraint.
- **NOT RUN:** Check was not attempted or remote infrastructure is not yet provisioned.
- **DEPLOYED:** Artifact is running in the target production environment and verified via live health check.

### 1.2 Definition of Done (DoD)
A feature or module within HackForge AI is considered **DONE** if and only if:
1. The code adheres strictly to the architectural specifications.
2. Automated unit, property, and integration tests have been written and pass with exit code `0`.
3. Static analysis checks (`cargo clippy -D warnings`, `cargo fmt --check`, `tsc --noEmit`, `eslint`) pass with zero warnings.
4. Acceptance criteria outlined in this document are demonstrably verified.

---

## 2. Module Acceptance Criteria

### 2.1 Module A: Opportunity Intelligence
- **AC-A01 (Directory Pagination):** `GET /api/v1/opportunities` returns paginated results adhering to `page` and `page_size` (or `per_page`). Parameterized SQL enforces `LIMIT` and `OFFSET` with bounded pages (max 100 records per page).  
  *Status:* **IMPLEMENTED & DATABASE-TESTED**
- **AC-A02 (Search & Filter Precision):** Searching across title, organization, or technology tags filters precisely. RLS policies and SQL constraints guarantee draft, cancelled, and archived opportunities are never exposed to public or regular users.  
  *Status:* **IMPLEMENTED & DATABASE-TESTED (17/17 SQL tests pass)**
- **AC-A03 (Opportunity Deep Dive):** `GET /api/v1/opportunities/{id}` returns full opportunity details, official sources, and atomic requirement evidence in a unified response. Direct queries for draft records return 404 without leaking existence.  
  *Status:* **IMPLEMENTED & DATABASE-TESTED**
- **AC-A04 (Bookmark Idempotency):** Calling `POST /api/v1/opportunities/{id}/save` (or `/api/v1/me/saved-opportunities`) safely upserts via `ON CONFLICT (user_id, opportunity_id) DO UPDATE SET notes = EXCLUDED.notes, priority = EXCLUDED.priority`.  
  *Status:* **IMPLEMENTED & DATABASE-TESTED**
- **AC-A05 (Administrative Authorization):** Administrative curation (`/api/v1/admin/*`) strictly requires server-side `AdminUser` validation (`app_metadata.role == 'admin'`). Ordinary users receive HTTP `403 Forbidden`. Database denies `INSERT/UPDATE/DELETE` on catalog tables to `anon` and `authenticated` roles.  
  *Status:* **IMPLEMENTED & DATABASE-TESTED**
- **AC-A06 (URL Protocol Whitelist):** `website_url`, `application_url`, and `canonical_url` inputs reject dangerous schemes (`javascript:`, `data:`, `file:`) and control characters at both domain validation and database check constraint levels.  
  *Status:* **IMPLEMENTED & DATABASE-TESTED**
- **AC-A07 (Evidence Presentation UI):** Next.js discovery (`/opportunities`) and detail (`/opportunities/[id]`) pages render official links, requirement evidence excerpts, and verification timestamps using Apple-like typography and accessible controls.  
  *Status:* **IMPLEMENTED, TYPECHECKED & COMPILED (`next build` exit 0)**

---

### 2.2 Module B: Eligibility Engine
- **AC-B01 (Strict 3-State Output):** Every call to `EligibilityEngine::evaluate` returns exactly one of `ELIGIBLE`, `INELIGIBLE`, or `NEEDS_VERIFICATION`. No other string or state is permissible.
- **AC-B02 (Zero-Assumption on Missing Data):** If a user profile has a `null` or missing `country_code`, and an opportunity requires `country_restriction`, the rule finding **must** evaluate to `NEEDS_VERIFICATION` with finding code `MISSING_PROFILE_DATA`. Under no circumstances may it evaluate to `ELIGIBLE`.
- **AC-B03 (Mandatory Rule Veto):** If an opportunity has 5 rules, and the user satisfies 4 but violates 1 mandatory rule (e.g., student requirement when user is not a student), the aggregate status **must** be `INELIGIBLE`.
- **AC-B04 (Citation Grounding):** Every rule finding includes a non-empty `citation` referencing the rule section and evidence text.
- **AC-B05 (Property Test Verification):** `proptest` suites prove that across 10,000 randomly generated profiles and rulesets:
  - Incomplete profiles never yield `ELIGIBLE`.
  - Evaluations are strictly deterministic and idempotent.

---

### 2.3 Module C: Matching Engine
- **AC-C01 (Score Range Invariant):** The computed `overall_score` must strictly satisfy $0.0 \le \text{overall\_score} \le 100.0$.
- **AC-C02 (Factor Transparency):** The API response must contain distinct, numeric sub-scores for:
  - `skills_score` (weight: 0.35)
  - `eligibility_score` (weight: 0.25)
  - `time_commitment_score` (weight: 0.20)
  - `portfolio_score` (weight: 0.20)
  Sum of weights must equal $1.00 \pm 0.001$.
- **AC-C03 (Ineligible Penalty):** When a user is evaluated as `INELIGIBLE`, the `eligibility_score` must be set to `0.0`, resulting in a mandatory penalty of at least 25 percentage points on the overall score.

---

### 2.4 Module D: Strategy Intelligence & Fallback
- **AC-D01 (Structured Output Compliance):** Generated strategy blueprints must validate against the JSON schema specified in `docs/AI_ARCHITECTURE.md`.
- **AC-D02 (Timeout Enforcement):** Any external Gemini API call that does not respond within 6.0 seconds is aborted, triggering the deterministic fallback engine.
- **AC-D03 (Zero-Downtime Fallback):** When the `GEMINI_API_KEY` is invalid or unset, calling `POST /api/v1/projects/{id}/strategy/generate` returns HTTP `200 OK` with a valid blueprint and `generation_source: "deterministic_fallback"`.
- **AC-D04 (Category Alignment):** The deterministic fallback selects templates that match the opportunity's primary tags (e.g., a "developer tools" hackathon receives a developer tools architecture template).

---

### 2.5 Module E: Execution Workspace
- **AC-E01 (Project Isolation):** User A cannot view, edit, or delete Project B owned by User B. Attempts return HTTP `404 Not Found` or `403 Forbidden`.
- **AC-E02 (Live Countdown Precision):** The workspace countdown component calculates remaining time against `opportunities.submission_deadline_at` with second-level precision, switching visual theme to warning (amber) at $< 24\text{ hours}$ and danger (red) at $< 6\text{ hours}$.
- **AC-E03 (Checklist State Persistence):** Toggling an item in the submission checklist persists immediately to `submission_checklists` and reflects on page reload.

---

### 2.6 Module F: Evidence and Trust Layer
- **AC-F01 (Canonical Source Presence):** 100% of curated opportunities in the database contain at least one verified source URL pointing to the official competition domain.
- **AC-F02 (Audit Trail Immutability):** Updates to project status or opportunity metadata generate an append-only row in `audit_events`. The table has no `UPDATE` or `DELETE` RLS policies.

---

## 3. Security & Quality Acceptance Gates

| Gate ID | Quality Check | Verification Command | Pass Criteria | Execution Status |
| :--- | :--- | :--- | :--- | :--- |
| **QG-01** | Rust Code Formatting | `cargo fmt --all -- --check` | Exit code 0, 0 files modified | **BLOCKED (Windows SAC os error 4551)** |
| **QG-02** | Rust Static Analysis | `cargo clippy --all-targets -- -D warnings` | Exit code 0, 0 warnings | **BLOCKED (Windows SAC os error 4551)** |
| **QG-03** | Rust Unit & Property Tests | `cargo test --all` | Exit code 0, all tests pass | **BLOCKED (Windows SAC os error 4551)** |
| **QG-04** | TypeScript Type Safety | `npm run typecheck` (`tsc --noEmit`) | Exit code 0, 0 type errors | **TESTED: PASS (Exit code 0)** |
| **QG-05** | Frontend Linting | `npm run lint` (`eslint .`) | Exit code 0, 0 ESLint errors | **TESTED: PASS (Exit code 0)** |
| **QG-06** | Browser E2E Tests | `npx playwright test` | Exit code 0, all browser flows pass | NOT RUN (Scheduled Prompt 11) |
| **QG-07** | Production Container Build | `docker build -t hackforge-server .` | Container builds successfully; size $< 50\text{MB}$ | NOT RUN (Scheduled Prompt 12) |
| **QG-08** | Container Healthcheck | `curl -f http://localhost:8080/api/v1/health` | Returns `200 OK` and `{"status":"ok","service":"hackforge-api"}` | NOT RUN (Scheduled Prompt 12) |
| **QG-09** | Secret Leak Audit | `git secrets --scan` / `trufflehog` | 0 credentials or secrets detected | NOT RUN (Scheduled Prompt 12) |
| **QG-10** | RLS Cross-Tenant Isolation | `psql -f apps/api/tests/database_security_verify.sql` | User B receives 0 rows when attempting to access User A's data | **TESTED: PASS (Verified in PostgreSQL 16)** |
| **QG-11** | JWT Algorithm Substitution Defense | `cargo test --test jwt_auth_spec` | Mismatched or `none` algorithm tokens unconditionally rejected with 401 | NOT RUN (Scheduled Prompt 04) |
| **QG-12** | Database Role Least-Privilege | `psql -f apps/api/tests/database_security_verify.sql` | `hackforge_backend` verified to have `rolbypassrls = false` and `rolsuper = false` | **TESTED: PASS (Verified in PostgreSQL 16)** |
