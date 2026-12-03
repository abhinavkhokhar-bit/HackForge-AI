# HackForge AI

> **Find the right opportunities. Prove your eligibility. Build a winning strategy.**

HackForge AI is an **evidence-first Hackathon and Opportunity Intelligence Platform** built for developers, researchers, and competitive builders. Instead of generic AI wrappers or noisy scraped directories, HackForge AI pairs deterministic eligibility verification with explainable compatibility scoring, evidence-grounded project strategy, and a persistent execution workspace.

---

## 1. The Problem

Technical competitors face three recurring failure modes in hackathons, grants, and fellowships:
1. **The Eligibility Trap:** Teams invest days building a project before discovering disqualifying fine-print rules (geography, student status, graduation year, IP pre-existence, or team size).
2. **The Generic Idea Trap:** Competitors build generic AI ideas disconnected from organizer problem statements, required deliverables, and judging criteria.
3. **The Execution Collapse:** Strong prototypes fail at submission due to poor milestone pacing and missed mandatory checklist items.

## 2. Target Users

- **Software Engineers & Indie Builders** evaluating hackathons and bounties under tight weekend or sprint schedules.
- **Students & Academic Researchers** navigating strict student-status, graduation-year, and jurisdictional eligibility rules.
- **Technical Teams** turning organizer requirements into structured, demonstrable MVP execution plans.

## 3. Six Core Capabilities

1. **Opportunity Intelligence & Evidence Catalog (`/opportunities`, `/opportunities/[id]`):**
   Curated catalog enforcing a canonical public status model (`published`, `active`, `submission_closed` visible; `draft`, `cancelled`, `archived` hidden) with verbatim `RequirementEvidence` excerpts and `OpportunitySource` citations.
2. **Deterministic 3-State Eligibility Engine:**
   Evaluates competitor profiles against organizer rules and produces `ELIGIBLE`, `INELIGIBLE`, or `NEEDS_VERIFICATION`. Missing, unknown, or stale data never passes silently.
3. **Explainable Opportunity Matching Engine:**
   Transparent `0–100` scoring across four dimensions (skills, technologies, experience level, weekly time bandwidth) paired with data-coverage percentage and confidence level (`HIGH`, `MEDIUM`, `LOW`).
4. **Evidence-Grounded Strategy Intelligence:**
   Synthesizes candidate project concepts, differentiation analysis, technical architecture, MVP scope boundaries, risk register, and a requirement traceability matrix. Supports optional server-side Gemini enrichment with automatic deterministic fallback.
5. **Integrated Competitor Workspace (`/`, `/profile`, `/saved`):**
   Unified Next.js 15 App Router frontend with profile readiness indicators, shortlist bookmarking (`HIGH`, `MEDIUM`, `LOW` priority), and context-preserving navigation.
6. **Execution Workspace (`/execution-plans/[id]`):**
   Persistent project plans, milestones, and checklist tasks backed by PostgreSQL composite foreign keys, idempotent plan initialization, and deterministic sprint progress tracking separated from verified organizer compliance.

## 4. What Makes HackForge Different

- **Eligibility vs. Matching Separation:** High skill fit never overrides an `INELIGIBLE` rule.
- **Conservative Missing-Data Semantics:** Unknown profile attributes trigger `NEEDS_VERIFICATION` and lower matching confidence instead of optimistic guesses.
- **Strict Provenance Classification:** Claims only receive `VERIFIED_ORGANIZER` provenance when `opportunity.verified_at` is present AND requirement-level `RequirementEvidence` links the specific rule to a `Verified` source.
- **Database-Enforced Multi-Tenancy:** Every user-owned table enforces PostgreSQL Row-Level Security (`FORCE ROW LEVEL SECURITY`) under the least-privilege `hackforge_backend` role (`NOSUPERUSER`, `NOBYPASSRLS`).

---

## 5. Architecture Overview

```mermaid
flowchart TD
    subgraph Client ["Client Layer (Next.js 15 App Router)"]
        UI["Tailwind CSS Editorial UI"]
        API["Typed API Client (apps/web/src/lib/api.ts)"]
    end

    subgraph Backend ["Backend Modular Monolith (Rust + Axum)"]
        CORS["Tower HTTP (CORS & TraceLayer)"]
        Auth["JWT Auth Middleware (HS256 / Asymmetric JWKS)"]
        Routes["REST API Handlers (apps/api/src/routes)"]
        Domain["Pure Domain Engines (crates/domain)"]
        Gemini["Optional Gemini Adapter (Server-Side Only)"]
    end

    subgraph Data ["Persistence Layer (PostgreSQL 16)"]
        PG[("PostgreSQL 16 + FORCE RLS")]
    end

    UI --> API
    API -->|HTTPS / REST + Bearer JWT| CORS
    CORS --> Auth
    Auth --> Routes
    Routes --> Domain
    Routes -->|Optional Enrichment / 8s Timeout| Gemini
    Gemini -.->|Unconfigured / Timeout / Error| Domain
    Routes -->|SQLx + Transaction-Local Identity| PG
```

---

## 6. Technology Stack

| Layer | Technology | Purpose |
| :--- | :--- | :--- |
| **Frontend** | Next.js 15 (App Router), React 19, TypeScript, Tailwind CSS | Responsive SSR/CSR UI across 7 routes |
| **Backend** | Rust, Axum 0.7, Tokio, Tower HTTP, SQLx 0.8 | Type-safe REST API and database repositories |
| **Domain** | Pure Rust (`crates/domain`) | Deterministic eligibility, matching, strategy, and execution progress |
| **Database** | PostgreSQL 16+ | 14 forward-only migrations, composite FKs, `FORCE ROW LEVEL SECURITY` |
| **Auth** | Supabase Auth (JWT) | Strict `iss`/`aud`/`exp`/`nbf` validation, `HS256` or `RS256`/`ES256` JWKS |
| **AI (Optional)** | Gemini API (`gemini-1.5-flash`) | Server-side concept enrichment with deterministic fallback |

---

## 7. Prerequisites

- **Node.js** 22+ and **npm** (for `apps/web`)
- **Docker** (for PostgreSQL 16 and Linux-based Rust builds on Windows hosts with Smart App Control)
- **Rust** stable toolchain (for native Linux/macOS builds or inside Docker)
- **PostgreSQL 16** (`psql` client or `postgres:16-alpine` container)

---

## 8. Local Setup & Environment Configuration

1. **Clone the repository and copy the environment template:**
   ```bash
   cp .env.example .env
   ```
2. **Configure `.env` with placeholders (never commit `.env`):**
   ```env
   APP_ENV=development
   API_HOST=127.0.0.1
   API_PORT=8080
   WEB_ORIGIN=http://localhost:3000
   NEXT_PUBLIC_API_BASE_URL=http://localhost:8080

   # Non-privileged backend role (provision LOGIN + password via SQL before starting API)
   DATABASE_URL=postgres://hackforge_backend:<YOUR_BACKEND_PASSWORD>@127.0.0.1:5433/hackforge_dev

   # Auth (use 'symmetric' for offline/local JWT testing or 'jwks' with Supabase)
   SUPABASE_URL=https://<your-project-id>.supabase.co
   SUPABASE_AUTH_MODE=jwks
   # SUPABASE_JWT_SECRET=<only-if-using-symmetric-mode>

   # Optional server-side Gemini enrichment (leave unset for pure deterministic mode)
   # GEMINI_API_KEY=<your-gemini-api-key>
   ```

---

## 9. Database Migrations & Seed Data

Start a disposable PostgreSQL 16 instance and apply all 14 migrations in chronological order:

```bash
# 1. Start PostgreSQL 16 container
docker run -d --name hackforge-pg -e POSTGRES_PASSWORD=postgres -p 5433:5432 postgres:16-alpine

# 2. Apply migrations in order
for f in apps/api/migrations/*.sql; do
  psql "postgres://postgres:postgres@127.0.0.1:5433/postgres" -v ON_ERROR_STOP=1 -f "$f"
done

# 3. Provision login password for least-privilege backend role
psql "postgres://postgres:postgres@127.0.0.1:5433/postgres" -c "ALTER ROLE hackforge_backend WITH LOGIN PASSWORD '<YOUR_BACKEND_PASSWORD>';"

# 4. (Optional) Seed sample opportunities
psql "postgres://postgres:postgres@127.0.0.1:5433/postgres" -v ON_ERROR_STOP=1 -f apps/api/scripts/seed_opportunities.sql
```

---

## 10. Running Locally

### Backend API (`apps/api`)
```bash
cargo run -p hackforge-api
# Health check: curl http://127.0.0.1:8080/api/v1/health
```

### Frontend Web (`apps/web`)
```bash
cd apps/web
npm ci
npm run dev
# Open http://localhost:3000
```

---

## 11. Test & Verification Commands

### Frontend (`apps/web`)
```bash
cd apps/web
npm ci
npm run typecheck
npm run lint
npm run build
```

### PostgreSQL 16 Security & Integrity Suites
```bash
for s in opportunity eligibility matching strategy execution; do
  psql "postgres://postgres:postgres@127.0.0.1:5433/postgres" -v ON_ERROR_STOP=1 -f "apps/api/tests/${s}_security_verify.sql"
done
```

### Backend Rust Workspace
```bash
cargo check --workspace --all-targets
cargo test --workspace
```
*Note for Windows hosts with Smart App Control (SAC):* If SAC blocks procedural-macro build scripts (`os error 4551`), run the workspace inside a disposable Linux Docker container without disabling SAC:
```bash
docker run --rm -v "$(pwd):/workspace" -w /workspace -e CARGO_TARGET_DIR=/tmp/target rust:1.85-slim-bookworm sh -c "cargo check --workspace --all-targets && cargo test --workspace"
```

---

## 12. Security & Evidence-Grounding Principles

- **Zero Privilege Leakage:** `hackforge_backend` has `NOSUPERUSER` and `NOBYPASSRLS`; every authenticated request establishes transaction-local JWT claims via `SET LOCAL` so pooled connections never leak identity across requests.
- **Database-Enforced Admin Boundary:** Administrative catalog mutations require both `AdminIdentity` proof in Rust and `public.is_admin_transaction()` in PostgreSQL (`admin`/`curator` role).
- **Server-Side AI Isolation:** `GEMINI_API_KEY` is never exposed to the browser, and AI output cannot override deterministic eligibility or fabricate verified organizer evidence.
- **Referential Integrity:** Composite foreign keys with PostgreSQL 16 column-list `ON DELETE SET NULL (milestone_id)` and `ON DELETE SET NULL (strategy_run_id)` prevent cross-plan/cross-tenant linking while preserving tasks and plans on deletion.

---

## 13. Public Static Demo Mode (Zero-Backend)

HackForge AI also supports a static public demo build (`NEXT_PUBLIC_DEMO_MODE=true`) that exports to `apps/web/out/` for free static hosting (such as Cloudflare Pages) with curated sample data, deterministic eligibility/matching/strategy engines, and browser-local `localStorage` persistence. See [docs/FREE_DEMO_DEPLOYMENT.md](docs/FREE_DEMO_DEPLOYMENT.md) for exact build and configuration instructions.

---

## 14. Known Limitations

- **Curated Ingestion (No Automated Crawling):** Opportunities, rules, and evidence are ingested via curated SQL seeds or admin endpoints (`POST /api/v1/admin/opportunities`); automated web crawling is not implemented.
- **Windows Host SAC Blocker:** Native Windows Cargo compilation is blocked on hosts enforcing Windows Smart App Control (`os error 4551`); Linux Docker or CI runners are required for Rust compilation on such hosts.
- **Live Gemini Endpoint Untested Without API Key:** Offline fallback and JSON schema rejection are verified in code, but live `gemini-1.5-flash` availability is not tested without a configured `GEMINI_API_KEY`.
- **Browser & Integration Test Suites:** Playwright E2E suites cover both the 10 full-stack user journeys (`apps/web/e2e/journeys.spec.ts`) and the static demo mode (`apps/web/e2e/demo.spec.ts`), alongside 149 Rust unit and PostgreSQL 16 integration tests.
- **Kiro Spec-Driven Development:** Root `.kiro/specs/evidence-status-badge/` documents the evidence-status badge feature (`requirements.md`, `design.md`, `tasks.md`) integrated into the opportunity eligibility UI and domain tests.
- **Static Demo Persistence:** In `NEXT_PUBLIC_DEMO_MODE=true`, edits are stored in browser `localStorage` only and do not sync across devices.
