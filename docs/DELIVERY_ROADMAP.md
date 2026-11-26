# HackForge AI — Delivery Roadmap & Implementation Milestones

> **Status: DESIGNED (Pre-Implementation Specification)**  
> *Notice: This document defines the planned engineering schedule. Only Phase 0 (Architecture & Specification) is complete; all development phases remain scheduled for implementation.*

---

## 1. Roadmap Overview & Timeline

This roadmap outlines the structured execution plan for building, testing, and deploying **HackForge AI** for the Kiroween 2026 hackathon. The timeline is organized into five sequential, verifiable phases.

```mermaid
gantt
    title HackForge AI Implementation Schedule
    dateFormat  YYYY-MM-DD
    section Phase 0: Architecture
    Engineering Blueprint & Specifications   :done, 2026-11-24, 1d
    section Phase 1: Core Domain (Rust)
    Database Migrations & FORCE RLS          :crit, 2026-11-25, 1d
    Deterministic Eligibility Engine & Proptest:crit, 2026-11-25, 2d
    Matching Engine & Scoring Invariants    :crit, 2026-11-26, 1d
    section Phase 2: API & Ingestion
    Axum Server & Multi-Alg JWT Middleware  :2026-11-26, 2d
    Curated Opportunities Dataset (20+ records):2026-11-27, 1d
    REST Endpoints & RFC 7807 Error Handling:2026-11-27, 2d
    section Phase 3: Strategy & Fallback
    Configurable Gemini Adapter (Strict JSON):2026-11-28, 1d
    Deterministic Heuristic Fallback Engine :2026-11-28, 1d
    section Phase 4: Frontend & Workspace
    Next.js Setup & Apple Minimalist Theme  :2026-11-29, 2d
    Opportunity Directory & Source Evidence :2026-11-29, 2d
    Execution Workspace & Countdown Checklist:2026-11-30, 2d
    section Phase 5: Verification & Demo
    Playwright E2E Suite & Security Audit   :2026-12-01, 1d
    Production Deployment & Demo Video      :crit, 2026-12-02, 1d
```

---

## 2. Detailed Phase Breakdown

### Phase 0: Architecture & Foundation (Completed)
- [x] Product Definition and Personas (`docs/PRODUCT_BRIEF.md`)
- [x] Product Requirements Document (`docs/PRODUCT_REQUIREMENTS.md`)
- [x] Modular Monolith System Architecture (`docs/SYSTEM_ARCHITECTURE.md`)
- [x] PostgreSQL & Supabase RLS Schema (`docs/DATABASE_DESIGN.md`)
- [x] RESTful API Contracts (`docs/API_CONTRACTS.md`)
- [x] STRIDE Threat Model & Security Controls (`docs/SECURITY_THREAT_MODEL.md`)
- [x] AI Provider & Fallback Specification (`docs/AI_ARCHITECTURE.md`)
- [x] Comprehensive Testing Strategy (`docs/TESTING_STRATEGY.md`)
- [x] Low-Cost Deployment Plan (`docs/DEPLOYMENT_STRATEGY.md`)
- [x] Kiro Spec-Driven Development Plan (`docs/KIRO_DEVELOPMENT_PLAN.md`)
- [x] Acceptance Criteria & Definition of Done (`docs/ACCEPTANCE_CRITERIA.md`)
- [x] Architectural Decision Records (`docs/ARCHITECTURAL_DECISIONS.md`)

---

## 3. 12-Prompt Sequential Engineering Roadmap

To ensure unambiguous sequencing and avoid coupling distinct concerns into oversized implementation turns, HackForge AI follows a strict 12-prompt roadmap:

| Prompt | Scope & Boundaries | Current Status |
| :--- | :--- | :--- |
| **Prompt 01** | Architecture, System Design & Engineering Blueprint | **COMPLETED** |
| **Prompt 02 / 02.1** | Repository Foundation, Monorepo Scaffold & Toolchain Diagnostics | **COMPLETED** |
| **Prompt 03** | **Database Foundation, Migrations, Constraints, Indexes & RLS Implementation**<br/>*(Strictly no authentication middleware or user session management)* | **IN PROGRESS** |
| **Prompt 04** | **Backend Authentication, Supabase JWT Verification & Authorization Middleware**<br/>*(Extracts verified user ID from JWT `sub` claim for transaction-local DB scoping)* | **SCHEDULED** |
| **Prompt 05** | Opportunity Management, Sources, Rules & Curated Seed Ingestion | **SCHEDULED** |
| **Prompt 06** | Deterministic Eligibility Engine (3-State evaluation & Proptest suites) | **SCHEDULED** |
| **Prompt 07** | Explainable Matching Engine (Multi-factor scoring & Proptest suites) | **SCHEDULED** |
| **Prompt 08** | Google Gemini AI Adapter & Deterministic Rule-Based Fallback Engine | **SCHEDULED** |
| **Prompt 09** | Strategy Generation & Opportunity Playbooks | **SCHEDULED** |
| **Prompt 10** | Execution Workspace, Milestones & Submission Checklists | **SCHEDULED** |
| **Prompt 11** | Full-Stack Integration, Vitest, and Playwright E2E Verification | **SCHEDULED** |
| **Prompt 12** | Production Hardening, Release Evidence Reporting & Submission Package | **SCHEDULED** |

---

### Phase 1: Core Domain & Data Layer in Rust (Days 1–2, Upcoming)
- **Goal:** Build the mathematically verified deterministic core and persistence layer.
- **Tasks:**
  1. Initialize multi-crate Cargo workspace (`server`, `crates/core`, `crates/eligibility`, `crates/matching`, `crates/persistence`).
  2. Apply SQLx migrations to Supabase PostgreSQL; verify `FORCE ROW LEVEL SECURITY` policies.
  3. Implement `EligibilityEngine::evaluate` with strict 3-state evaluation and zero-assumption rule.
  4. Write `proptest` suites for eligibility invariants (missing data, single failure, idempotency).
  5. Implement `MatchingEngine::calculate` with weighted multi-factor scoring.
  6. Write `proptest` suites verifying score boundaries $[0.0, 100.0]$ and penalty multipliers.
- **Verification Gate:** `cargo test --all` exits 0 with 100% test success; zero compiler warnings.

---

### Phase 2: Ingestion, Auth & Axum API Layer (Days 2–3, Upcoming)
- **Goal:** Stand up the HTTP transport and secure endpoints.
- **Tasks:**
  1. Implement Tower HTTP middleware: CORS, token-bucket rate limiting, tracing.
  2. Implement Supabase JWT verification extractor supporting deployment-specific signing mode (`HS256` or asymmetric JWKS) with algorithm substitution prevention.
  3. Implement Curated Ingestion Seed script with 20+ realistic hackathons (with source citations and atomic rules).
  4. Implement `/api/v1/opportunities`, `/api/v1/profile`, and `/api/v1/opportunities/{id}/evaluate`.
  5. Implement SSRF-safe URL validator for source verification.
- **Verification Gate:** Integration tests confirm 401 on missing auth, 403 on IDOR attempts, and valid JSON on public endpoints.

---

### Phase 3: Strategy Intelligence & Fallback (Day 4, Upcoming)
- **Goal:** Deliver actionable hackathon playbooks with zero dependency on paid or unstable AI.
- **Tasks:**
  1. Implement `StrategyIntelligenceProvider` trait in Rust.
  2. Implement `GeminiStrategyAdapter` with configurable `GEMINI_MODEL` (verified against Google model catalogue), 6s enforcement timeout, structured JSON schema output, and error mapping.
  3. Implement `DeterministicFallbackAdapter` with category-indexed architectural templates.
  4. Implement coordinator that cascades to fallback on any Gemini timeout or failure.
  5. Wire strategy blueprint generation into `/api/v1/projects/{id}/strategy/generate`.
- **Verification Gate:** Test with invalid API key; verify strategy blueprint still generates instantaneously with `generation_source: "deterministic_fallback"`.

---

### Phase 4: Frontend MVP & Execution Workspace (Days 5–6, Upcoming)
- **Goal:** Create a polished, responsive, Apple-inspired web interface.
- **Tasks:**
  1. Initialize Next.js 15+ App Router with Tailwind CSS and shadcn/ui.
  2. Build Opportunity Directory with instant search, format filters, and prize sorting.
  3. Build Opportunity Deep Dive with verified source drawer and atomic eligibility rule breakdown.
  4. Build Eligibility Evaluation drawer with visual badges (`ELIGIBLE`, `INELIGIBLE`, `NEEDS_VERIFICATION`) and cited findings.
  5. Build Match Score Breakdown displaying the 4 weighted factors.
  6. Build Execution Workspace featuring:
     - Milestone roadmap with progress meter.
     - Live submission countdown timer with warning colors.
     - Interactive Submission Verification Checklist.
- **Verification Gate:** All pages load in $< 200\text{ms}$; zero console errors; Lighthouse accessibility score $> 95$.

---

### Phase 5: Hardening, E2E Verification & Demo Delivery (Day 7, Upcoming)
- **Goal:** Polish, verify, containerize, and present the platform.
- **Tasks:**
  1. Write Playwright E2E test covering full journey (Search $\to$ Evaluate $\to$ Save $\to$ Strategy $\to$ Checklist).
  2. Build production multi-stage Docker container; verify healthcheck at `/api/v1/health`.
  3. Deploy Next.js to Vercel and Axum container to validated target host (Fly.io / Koyeb / VPS).
  4. Record a crisp 3-minute demo video demonstrating:
     - Real-time eligibility evaluation catching a disqualification clause.
     - Match scoring showing factor explanations.
     - Strategy generation with deterministic fallback transparency.
     - Workspace submission checklist in action.
- **Verification Gate:** Production deployment live on public URL; zero broken links; demo video published.

---

## 3. Scope Management & Triage Cut-Lines

If implementation velocity slows or unexpected blockers arise during the hackathon, features will be triaged strictly according to this cut-line priority:

| Priority | Feature / Capability | Action If Constrained |
| :--- | :--- | :--- |
| **P0 (Critical)** | Deterministic 3-State Eligibility Engine in Rust | **Non-negotiable.** Must be completed with property tests. |
| **P0 (Critical)** | Curated Directory with Evidence Citations | **Non-negotiable.** Minimum 10 high-fidelity records. |
| **P0 (Critical)** | Explainable Matching Score Breakdown | **Non-negotiable.** Multi-factor formula must be visible. |
| **P0 (Critical)** | Execution Workspace Submission Checklist | **Non-negotiable.** Core deliverable preventing disqualification. |
| **P1 (High)** | Deterministic Rule-Based Strategy Fallback | **Non-negotiable.** Ensures system works with zero AI keys. |
| **P1 (High)** | Next.js Apple-inspired UI & Dark Mode | High priority for demo impact. |
| **P2 (Medium)** | Gemini AI Dynamic Strategy Generation | **First cut-line:** If API quota or integration delays occur, use 100% deterministic fallback. |
| **P3 (Low)** | Custom User Priority Notes on Saved Events | **Second cut-line:** Simplify saved events to basic boolean toggle. |
| **P4 (Deferred)** | Automated External URL Scraper | **Deferred to Phase 2 post-hackathon.** Curated seed is fully sufficient. |
