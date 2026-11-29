# HackForge AI — Product Requirements Document (PRD)

> **Status: DESIGNED (Pre-Implementation Specification)**  
> *Notice: This document specifies the functional and non-functional requirements for HackForge AI. All modules are in the DESIGNED state.*

## 1. System Scope & Architecture Overview

HackForge AI delivers an evidence-first platform across six integrated modules:
1. **Module A: Opportunity Intelligence**
2. **Module B: Eligibility Engine**
3. **Module C: Matching Engine**
4. **Module D: Strategy Intelligence**
5. **Module E: Execution Workspace**
6. **Module F: Evidence and Trust Layer**

---

## 2. Detailed Functional Requirements

### 2.1 Module A: Opportunity Intelligence
The system must maintain and serve curated, structured records of technical hackathons, grants, and bounties.

- **FR-A01 (Opportunity Directory):** Users can browse a paginated list of active, upcoming, and past opportunities with metadata including title, host organization, prize pool, deadline, format (online/in-person/hybrid), and primary tracks.
- **FR-A02 (Multi-Dimensional Search & Filtering):**
  - Text search across titles, descriptions, sponsors, and tags.
  - Faceted filters: Format (Virtual, Physical, Hybrid), Eligibility category, Location/Jurisdiction, Primary Tech Stacks, Total Prize Pool range, Submission Deadline range.
- **FR-A03 (Opportunity Deep Dive):** View full opportunity profiles including sponsor tracks, judging criteria, official rules, source references, and verification timestamps.
- **FR-A04 (Opportunity Bookmarking):** Authenticated users can save/bookmark opportunities to their personal watchlist with custom priority notes.
- **FR-A05 (Controlled Data Entry & Ingestion):** Administrators and authorized curators can input structured opportunity records with validated requirement schemas and original source URLs.

### 2.2 Module B: Eligibility Engine
The core deterministic verification engine that assesses user eligibility against opportunity rules.

- **FR-B01 (Strict Three-State Evaluation):**
  Every eligibility assessment must evaluate to exactly one of three states:
  1. `ELIGIBLE`: Profile explicitly satisfies all defined rules with supporting evidence.
  2. `INELIGIBLE`: Profile explicitly violates at least one non-negotiable rule.
  3. `NEEDS_VERIFICATION`: Insufficient data exists in the user profile, or the rule requires external clarification (e.g., ambiguous university accreditation).
- **FR-B02 (Zero-Assumption Axiom):** The engine must **never** interpret missing or null profile fields as proof of eligibility. Missing information automatically forces status to `NEEDS_VERIFICATION`.
- **FR-B03 (Rule Evaluation Dimensions):**
  - **Country & Geographic Jurisdiction:** Allowed/restricted countries, sanctioned regions, residency requirements.
  - **Age Limitations:** Minimum age (e.g., 18+) and maximum age (e.g., under 25 youth tracks).
  - **Student & Academic Status:** Active enrollment requirement, degree level, expected graduation date.
  - **Team Size Bounds:** Minimum and maximum allowed team members (e.g., solo only, 2–4 members).
  - **Format Constraints:** Physical attendance mandatory vs. remote participation allowed.
  - **Hardware vs. Software Focus:** Pure software, hardware shipping requirements, specialized testbed access.
  - **Prior Code & IP Rules:** Fresh codebases required vs. existing projects allowed with explicit change logs.
- **FR-B04 (Citations & Explanations):** Every evaluation result must return an array of human-readable explanations citing the specific rule clause, required condition, evaluated user attribute, and official source link.

### 2.3 Module C: Matching Engine
An explainable, multi-factor compatibility engine that ranks opportunities for a given user or team.

- **FR-C01 (Explainable Match Scoring):** Match scores range from `0` to `100` and are broken down into discrete, audited sub-scores:
  - **Skills Overlap (30% weight):** Overlap between user skills and opportunity sponsor/rule requirements.
  - **Technology Overlap (25% weight):** Overlap between user primary technologies and opportunity core stack.
  - **Experience-Level Fit (15% weight):** Alignment between competitor experience level and opportunity expected baseline.
  - **Available-Time Fit (15% weight):** Comparison between user available hours per week and event timeline intensity.
  - **Opportunity Preference & Context Fit (15% weight):** Logistical compatibility (online vs in-person/hybrid location, student vs professional, builder portfolio proofs).
  - **Data Coverage & Confidence:** Scores report `coverage_percentage` and `confidence` (`HIGH`, `MEDIUM`, `LOW`) based on data availability, preventing missing fields from masquerading as high confidence.
  - **Eligibility Integration:** Eligibility status (`ELIGIBLE`, `NEEDS_VERIFICATION`, `INELIGIBLE`, `NOT_ASSESSED`) is maintained separately; matching never overrides or modifies eligibility.
- **FR-C02 (Transparent Score Breakdown):** The API must return the full mathematical contribution of each factor, showing why an opportunity ranked high or low, along with strongest/weakest factors, missing skills/stack, and actionable improvement recommendations. Zero LLM dependency in the scoring loop.

### 2.4 Module D: Strategy Intelligence
Strategic planning and architecture recommendations tailored to opportunity prize tracks.

- **FR-D01 (Concept Blueprinting):** Synthesizes judging rubrics and track goals into 2–3 viable project concepts with technical value propositions.
- **FR-D02 (Competitive Differentiation Analysis):** Highlights typical hackathon submissions in the chosen category and articulates 3 concrete technical vectors to stand out to judges.
- **FR-D03 (Architecture & Stack Advisory):** Recommends specific libraries, SDKs, database choices, and deployment configurations aligned with sponsor prize criteria.
- **FR-D04 (MVP Scope Definition):** Divides features into "Must-Have for Demo", "Differentiating Polish", and "Post-Hackathon Roadmap" to prevent over-scoping.
- **FR-D05 (Deterministic Fallback Protocol):** When the AI provider is unavailable, rate-limited, or disabled, the module serves curated, rule-based architectural templates matching the opportunity's tags.

### 2.5 Module E: Execution Workspace
An operational project cockpit enabling teams to progress from ideation to final submission.

- **FR-E01 (Workspace Project Profile):** Create and configure a project linked to a saved opportunity, defining title, elevator pitch, repository URL, and demo URL.
- **FR-E02 (Milestone Pacing):** Interactive roadmap dividing the hackathon into 4 standard phases:
  1. *Foundation & Scaffolding* (Setup, data models, auth)
  2. *Core Engine & Integration* (Business logic, sponsor APIs)
  3. *UI & Verification* (User experience, edge cases, tests)
  4. *Submission Deliverables* (Demo video, documentation, deployment checks)
- **FR-E03 (Live Deadline Countdown):** Dynamic countdown timer reflecting the official submission cutoff, featuring configurable warning thresholds (e.g., 6 hours left = Code Freeze).
- **FR-E04 (Submission Verification Checklist):** Interactive checklist validating essential deliverables:
  - [ ] Public repository with permissible open-source license
  - [ ] Working public deployment URL (HTTPS verified)
  - [ ] 2-3 minute unlisted demo video (recorded and captioned)
  - [ ] README with problem statement, architecture diagram, and sponsor integration proofs
  - [ ] Verified compliance with prior-code disclosure rules

### 2.6 Module F: Evidence and Trust Layer
The transparency and audit subsystem anchoring all platform claims in verifiable sources.

- **FR-F01 (Requirement Source Linkage):** Every eligibility rule, prize track, and judging criterion must store the canonical source URL and an exact excerpt.
- **FR-F02 (Verification Timestamps):** Maintain `verified_at` and `verified_by` metadata on all opportunity records to indicate data freshness.
- **FR-F03 (Confidence & Uncertainty Metrics):** Explicitly render high, medium, or low confidence indicators based on source recency and authoritative domain validation.
- **FR-F04 (Audit Trail):** Immutable audit log recording changes to eligibility rules, opportunity deadlines, and user eligibility assessments.

---

## 3. Non-Functional Requirements (NFR)

### 3.1 Performance & Latency
- **NFR-P01:** Backend API responses for search, filtering, and opportunity details must achieve P95 latency $< 100\text{ms}$.
- **NFR-P02:** Deterministic eligibility and match scoring for a single opportunity must compute in $< 15\text{ms}$ in Rust.
- **NFR-P03:** Total bundle size for the Next.js client-side application must remain under $250\text{KB}$ gzipped for initial load.

### 3.2 Security & Compliance
- **NFR-S01:** All authenticated endpoints must verify Supabase JWTs cryptographically using RS256/EdDSA public keys.
- **NFR-S02:** Strict server-side authorization: users may only read or write their own saved opportunities, profile data, and execution workspaces.
- **NFR-S03:** Protection against OWASP Top 10 vulnerabilities (SQLi, XSS, CSRF, SSRF, IDOR).
- **NFR-S04:** All external URLs must be validated against SSRF blocklists (prevent internal metadata/localhost requests).

### 3.3 Reliability & Availability
- **NFR-R01:** Core platform (Modules A, B, C, E, F) must maintain 99.9% uptime and operate completely independently of external AI availability.
- **NFR-R02:** Database connections managed via SQLx connection pool with health checks and graceful reconnection.

---

## 4. Scope Boundaries & Release Phasing

```mermaid
gantt
    title HackForge AI Release Boundary Matrix
    dateFormat  YYYY-MM-DD
    section MVP (Hackathon Core)
    Opportunity Directory & Search (Curated)    :crit, 2026-11-25, 4d
    Deterministic 3-State Eligibility Engine    :crit, 2026-11-26, 4d
    Explainable Matching Engine                 :crit, 2026-11-27, 3d
    Execution Workspace & Submission Checklist  :crit, 2026-11-28, 4d
    Evidence & Trust Layer Base                :crit, 2026-11-26, 3d
    Strategy Intelligence with Rule Fallback    :active, 2026-11-29, 3d
    Next.js Editorial UI & Workspace Cockpit    :active, 2026-11-30, 4d
    
    section Phase 2 (Post-Hackathon)
    Automated URL Scraper with SSRF Gateway     :2026-12-05, 7d
    Multi-user Team Collaboration & Invites     :2026-12-10, 7d
    Calendar Sync (Google/iCal Integration)     :2026-12-15, 5d
```

### 4.1 In Scope for MVP
- Curated opportunity directory with 20+ realistic, high-fidelity competition records.
- Deterministic 3-state eligibility engine running in Rust with evidence citations.
- Mathematical match scoring engine with factor contribution breakdowns.
- Execution workspace with milestone pacing and submission verification checklist.
- Gemini AI Strategy generator with instantaneous deterministic rule fallback.
- Next.js responsive frontend featuring Apple-inspired editorial aesthetics.

### 4.2 Out of Scope for MVP
- Live automated web crawling/scraping of external portals.
- Automated external form submission or registration bots.
- Paid payment gateways or premium subscription billing.
- Real-time team video/audio collaboration.
- Multi-tenant enterprise SSO (SAML/Okta).

---

## 5. Frontend Product Integration & User Workflows (Prompt 09)

### 5.1 End-to-End Primary Journey
HackForge AI connects all core backend engines through a unified, responsive client experience:
1. **Competitor Profile (`/profile`)**: Captures verified personal jurisdiction (ISO country code, age, region), academic standing (student status, institution, graduation year, degree level), technical profile (core skills, primary technologies, experience tier), and weekly sprint bandwidth ($1-168$ hours). Computes dynamic profile readiness with explanations of how missing attributes trigger conservative eligibility warnings and matching uncertainty penalties.
2. **Catalog Discovery (`/opportunities`)**: Multi-dimensional search, faceted filtering (categories, formats, remote-only, technologies, sorting), and honest date/prize representations.
3. **Evidence-Grounded Inspection (`/opportunities/[id]#overview` & `#evidence`)**: Verbatim requirement quotes, source URLs, publisher attribution, and retrieval timestamps.
4. **Deterministic Eligibility Screening (`/opportunities/[id]#eligibility`)**: 3-state output (`ELIGIBLE`, `INELIGIBLE`, `NEEDS_VERIFICATION`) with rule-by-rule breakdowns and evidence citations.
5. **Opportunity Compatibility Fit (`/opportunities/[id]#matching`)**: Explainable dimensional scoring ($0-100$) across skills, tech stack, experience, and available time with missing-data indicators and confidence metrics.
6. **Evidence-Grounded Strategy Intelligence (`/opportunities/[id]#strategy`)**: Actionable project concepts, differentiation, architecture, MVP scope, roadmap milestones, risk register, and requirement coverage matrix.
7. **Saved Shortlist (`/saved`)**: Priority bookmarking (`HIGH`, `MEDIUM`, `LOW`), custom competitor notes, and direct jump to evaluation.
8. **Navigation Shell (`Navbar.tsx` & `layout.tsx`)**: Responsive header with active link states, mobile drawer menu, and persistent workflow orientation.

---

## 6. Execution Workspace (Prompt 10)

### 6.1 Purpose & Workflow
The Execution Workspace converts generated strategy roadmaps into a persistent, user-specific project execution plan:
$$\text{Opportunity} \longrightarrow \text{Strategy} \longrightarrow \text{Execution Plan} \longrightarrow \text{Milestones} \longrightarrow \text{Tasks} \longrightarrow \text{Completion}$$

### 6.2 Key Capabilities & Invariants
- **Plan Initialization**: Created via `POST /api/v1/opportunities/:id/execution-plans` with optional seeding from an active strategy run.
- **Milestone & Task Hierarchy**: Structured project phases (`ExecutionMilestone`) containing actionable tasks (`ExecutionTask`) with priorities (`LOW`, `MEDIUM`, `HIGH`) and statuses (`TODO`, `IN_PROGRESS`, `BLOCKED`, `COMPLETED`).
- **Deterministic Progress Tracking**: Progress metrics are calculated by the backend from persisted task and milestone records.
  - An empty plan ($0$ tasks) strictly reports $0.0\%$ completion (never $100\%$).
  - Percentages are computed as $\text{round}((\text{completed} / \text{total}) \times 100, 1)$.
- **Compliance Separation Invariant**: The UI and domain models maintain an explicit distinction between competitor sprint progress and verified organizer compliance. Completing a task does NOT automatically guarantee compliance with competition rules.
- **Advisory Warnings**: Execution plans generated without an active strategy run or for opportunities with provisional/ineligible status carry explicit non-actionable or provisional warnings.

---

## 7. Integration, Security & Release Readiness Audit (Prompt 11)

### 7.1 Cross-Module Invariant Hardening
1. **Multi-Tenant Referential Integrity**:
   - Replaced single-column milestone and strategy foreign keys with composite constraints `(milestone_id, execution_plan_id)` and `(strategy_run_id, user_id, opportunity_id)`.
   - Prevents cross-plan milestone association and cross-tenant/cross-opportunity strategy run hijacking at the database engine level.
2. **Execution Plan Idempotency**:
   - `POST /api/v1/opportunities/:id/execution-plans` returns `200 OK` with the existing `ExecutionPlanDetail` if a plan already exists, preventing accidental overwrites of competitor sprint progress or status resets.
   - Enforces concept validation: selected concepts must exist in the associated strategy run.
3. **Truthful Strategy Provenance**:
   - Eliminated artificial `confidence_score >= 0.9` shortcut that previously granted `VERIFIED_ORGANIZER` status.
   - Enforces strict verification gate: `VERIFIED_ORGANIZER` requires both `opportunity.verified_at` and `source.verification_status == Verified`.
4. **Zero-Defect Quality Gates**:
   - Next.js production build (`npm run build`), TypeScript compiler (`tsc --noEmit`), and ESLint (`npm run lint`) pass with 0 errors and 0 warnings across all 7 routes.

