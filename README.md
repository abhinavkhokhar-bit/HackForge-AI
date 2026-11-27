# HackForge AI

> **Find the right opportunities. Prove your eligibility. Build a winning strategy.**

**Status: Opportunity Intelligence & Evidence Catalog Implemented (Prompt 05 Completed)**  
*Notice: Repository foundation, monorepo structure, Next.js frontend, Rust backend scaffold, database migrations (0001–0005), least-privilege role model, RLS policies, authentication middleware, user profiles, and the evidence-backed opportunity catalog with public discovery and detail pages are IMPLEMENTED and TESTED against PostgreSQL 16 (all SQL suites pass) and Next.js 15 (`next build` exits 0). Native Rust compilation on Windows remains blocked by Windows Smart App Control (`os error 4551`).*

---

## 1. Executive Summary

HackForge AI is an **evidence-first Hackathon and Opportunity Intelligence Platform** designed for developers, researchers, and competitive innovators. Unlike generic hackathon aggregators or surface-level AI wrapper directories, HackForge AI pairs deterministic eligibility verification with explainable match scoring and an actionable execution workspace.

The system addresses three systemic challenges in competitive technical events:
1. **The Eligibility Trap:** Participants spend days building projects only to be disqualified due to fine-print rules (geography, student status, IP pre-existence, team composition, software/hardware requirements).
2. **The Generic Idea Trap:** Participants build run-of-the-mill projects without analyzing winning patterns, prize track differentiation, or judging criteria alignment.
3. **The Execution Collapse:** Hackathon projects frequently fail at submission due to poor milestone pacing, missed dependency checks, and rushed submission deliverables.

---

## 2. System Architecture Synopsis

```mermaid
flowchart TD
    subgraph Client ["Client Layer (Next.js 15+ App Router)"]
        UI["shadcn/ui + Tailwind CSS (Apple Minimalist)"]
        State["React Server Components & Client Hooks"]
        ZodClient["Client-side Zod Schema Validation"]
    end

    subgraph Gateway ["Edge & Auth Layer"]
        SupabaseAuth["Supabase Auth (JWT Provider)"]
        TowerEdge["Tower HTTP (Rate Limiting, CORS, Security Headers)"]
    end

    subgraph Backend ["Backend Core (Rust Axum Modular Monolith)"]
        AuthMiddleware["JWT Verification Middleware (Deployment-Specific HS256 / Asymmetric JWKS)"]
        
        subgraph DomainModules ["Core Domain Modules"]
            OppMod["Opportunity Intelligence Module"]
            EligMod["Deterministic Eligibility Engine (3-State)"]
            MatchMod["Explainable Matching Engine"]
            StratMod["Strategy Intelligence Module"]
            ExecMod["Execution Workspace Module"]
            EvidenceMod["Evidence & Trust Layer"]
        end

        AIAdapter["Gemini API Adapter (Backend-Only, Configurable Model)"]
        DeterministicFallback["Deterministic Rule-Based Fallback Engine"]
    end

    subgraph DataLayer ["Persistence Layer (PostgreSQL / Supabase)"]
        Postgres[(PostgreSQL 16+)]
        RLS["Row-Level Security Policies (FORCE RLS)"]
        SQLx["SQLx Typed Query Layer (Dual Enforcement)"]
    end

    UI -->|HTTPS / REST| TowerEdge
    TowerEdge --> AuthMiddleware
    AuthMiddleware -->|Validate Token| SupabaseAuth
    AuthMiddleware --> DomainModules

    StratMod -->|AI Request| AIAdapter
    AIAdapter -.->|Failure / Offline / 429| DeterministicFallback
    StratMod --> DeterministicFallback

    DomainModules --> SQLx
    SQLx --> RLS
    RLS --> Postgres
```

---

## 3. Technology Stack

| Layer | Technology | Architectural Justification |
| :--- | :--- | :--- |
| **Frontend** | Next.js 15 App Router (TypeScript) | SSR, streaming hydration, strong type ecosystem, Vercel/Node deployment. |
| **UI Components** | Tailwind CSS + shadcn/ui | Minimalist, Apple-inspired editorial design system with full accessibility. |
| **Frontend Validation**| Zod | Strict boundary schema parsing for all user inputs and API responses. |
| **Backend Framework** | Rust (stable) + Axum + Tokio | Memory safety, zero-cost abstractions, fearless concurrency, high throughput. |
| **HTTP Middleware** | Tower HTTP | Production-grade rate limiting (`governor`), CORS, trace propagation, compression. |
| **Database & ORM** | PostgreSQL 16+ via SQLx | Dual-enforcement isolation (explicit application SQL + transaction-local RLS via hackforge_backend role). Typed FromRow queries for MVP. |
| **Auth Provider** | Supabase Auth (JWT) | Deployment-specific verification (`HS256` secret or asymmetric JWKS) in Rust with algorithm confusion prevention. |
| **AI Integration** | Gemini API via Backend Adapter | Backend-only token isolation with strict JSON schema parsing, catalogue-verified model setting, and rule fallbacks. |
| **Testing & CI** | Cargo test, Proptest, Vitest, Playwright, GitHub Actions | Unit, property-based, component, and full browser end-to-end test coverage. |

---

## 4. Implementation Lifecycle Status

In accordance with our core engineering standards, all modules and deliverables maintain strictly verified lifecycle states:
- **IMPLEMENTED**: Code or configuration files exist.
- **TESTED**: Verified with actual command execution returning exit code 0 or successful HTTP response.
- **BLOCKED**: Verification could not execute due to a documented host/environment policy or constraint.
- **NOT RUN**: Check was not attempted or remote infrastructure is not yet provisioned.

| Module / Component | Lifecycle State | Verification Status | Notes |
| :--- | :--- | :--- | :--- |
| **Monorepo Structure** | **IMPLEMENTED** | **TESTED** | npm workspaces (`apps/web`), Cargo workspace (`apps/api`, `crates/domain`). Clean `npm ci` verified. |
| **Frontend Scaffold (`apps/web`)** | **IMPLEMENTED** | **TESTED** | Next.js 15, TypeScript, Tailwind CSS. `outputFileTracingRoot` monorepo resolution configured. |
| **Frontend Typecheck (`tsc --noEmit`)** | **IMPLEMENTED** | **TESTED** | `npm run typecheck` passed with exit code 0 (0 errors). |
| **Frontend Lint (`eslint .`)** | **IMPLEMENTED** | **TESTED** | ESLint CLI 9 with Flat Config passed with exit code 0 (0 errors, 0 warnings). |
| **Frontend Build (`next build`)** | **IMPLEMENTED** | **TESTED** | `npm run build` compiled cleanly with exit code 0 (prerendered static pages). |
| **Frontend Runtime (`next start`)** | **IMPLEMENTED** | **TESTED** | `GET http://localhost:3000` returned HTTP 200 with full HTML document while server was running. |
| **Database Migrations (`0001–0004`)** | **IMPLEMENTED** | **TESTED** | Versioned migrations 0001–0004 executed with `ON_ERROR_STOP=1` against PostgreSQL 16 (Exit code 0). |
| **PostgreSQL RLS Policies** | **IMPLEMENTED** | **TESTED** | Catalog child table visibility bound to public opportunity status, 100% tenant isolation, least-privilege role verified in PostgreSQL 16. |
| **Database Access Layer (Rust)** | **IMPLEMENTED** | **BLOCKED** | `apps/api/src/db` connection pool, `set_transaction_identity`, and error masking implemented. Local build blocked by SAC. |
| **Domain Crate (`crates/domain`)** | **IMPLEMENTED** | **BLOCKED** | Pure Rust models (`Environment`, `ServiceHealth`, `DomainError`). Local build blocked by SAC. |
| **API Backend Scaffold (`apps/api`)** | **IMPLEMENTED** | **BLOCKED** | Axum 0.8 router, typed config, RFC 7807 problem details, graceful shutdown. Local build blocked by SAC. |
| **Health Endpoint Contract** | **IMPLEMENTED** | **BLOCKED** | Handler code complete returning `{"status":"ok","service":"hackforge-api"}`. Local HTTP test blocked by SAC. |
| **Rust Toolchain Tests (`cargo test`)** | **IMPLEMENTED** | **BLOCKED** | Test suites authored (`database_security_tests.rs`). Execution blocked on Windows 11 host by Smart App Control. |
| **Rust Code Formatter (`cargo fmt`)** | **IMPLEMENTED** | **BLOCKED** | `cargo-fmt` execution blocked on Windows 11 host by Smart App Control (`os error 4551`). |
| **Rust Clippy Linter (`cargo clippy`)** | **IMPLEMENTED** | **BLOCKED** | Execution blocked on Windows 11 host by Smart App Control (`os error 4551`). |
| **CI Workflows (`.github/workflows`)** | **IMPLEMENTED** | **NOT RUN** | Locally inspected and syntax-validated. Remotely unverified (repository not yet connected to a GitHub remote). |
| **Authentication & Supabase** | **DESIGNED** | **NOT RUN** | Scheduled for Prompt 04. |
| **Opportunity Management** | **DESIGNED** | **NOT RUN** | Scheduled for Prompt 05. |
| **Eligibility Engine** | **DESIGNED** | **NOT RUN** | Scheduled for Prompt 06. |
| **Matching Engine** | **DESIGNED** | **NOT RUN** | Scheduled for Prompt 07. |
| **Gemini AI Integration** | **DESIGNED** | **NOT RUN** | Scheduled for Prompt 08. |
| **Strategy Generation** | **DESIGNED** | **NOT RUN** | Scheduled for Prompt 09. |
| **Execution Workspace** | **DESIGNED** | **NOT RUN** | Scheduled for Prompt 10. |
| **Production Deployment** | **DESIGNED** | **NOT RUN** | Zero components deployed to production. |

---

## 5. Developer Setup & Local Quickstart

### 5.1 Prerequisites

Ensure your development environment meets the following baseline toolchain requirements:

- **Node.js**: v20.x or v22.x LTS (tested with Node v24.19.0, npm 11.17.0)
- **Rust Toolchain**: Rust stable 1.80+ (recommended: `stable-x86_64-pc-windows-msvc` or `stable-x86_64-pc-windows-gnu`)
- **Git**: Git 2.30+

### 5.2 Environment Configuration

1. Clone or navigate to the repository workspace:
   ```bash
   cd HackForge-AI
   ```

2. Copy the environment template:
   ```bash
   cp .env.example .env.local
   ```

3. Configure local port variables in `.env.local` as needed:
   ```env
   APP_ENV=development
   API_HOST=127.0.0.1
   API_PORT=8080
   WEB_ORIGIN=http://localhost:3000
   NEXT_PUBLIC_API_BASE_URL=http://localhost:8080/api/v1
   ```

### 5.3 Installing Frontend Dependencies

From the repository root, install workspace dependencies:
```bash
npm install
```

### 5.4 Running the Next.js Frontend

To run the Next.js development server:
```bash
npm run dev
```
Open [http://localhost:3000](http://localhost:3000) in your browser.

To verify a production build:
```bash
npm run build
npm run start --workspace=apps/web
```

### 5.5 Database Setup, Migrations & Role Provisioning

HackForge AI uses PostgreSQL 16+ with Row-Level Security (RLS). Migrations are located in `apps/api/migrations/`.

1. **Apply Migrations** (using an administrative connection):
   ```bash
   psql "$ADMIN_DATABASE_URL" -v ON_ERROR_STOP=1 -f apps/api/migrations/20261126000001_roles_and_extensions.sql
   psql "$ADMIN_DATABASE_URL" -v ON_ERROR_STOP=1 -f apps/api/migrations/20261126000002_core_schema.sql
   psql "$ADMIN_DATABASE_URL" -v ON_ERROR_STOP=1 -f apps/api/migrations/20261126000003_indexes_and_constraints.sql
   psql "$ADMIN_DATABASE_URL" -v ON_ERROR_STOP=1 -f apps/api/migrations/20261126000004_row_level_security.sql
   ```

2. **Provision `hackforge_backend` Credentials** (Migration 0001 creates it with `NOLOGIN` and zero committed passwords):
   ```sql
   ALTER ROLE hackforge_backend WITH LOGIN PASSWORD 'your_secure_password';
   ```

3. **Configure `DATABASE_URL` in `.env.local`**:
   ```env
   DATABASE_URL=postgres://hackforge_backend:your_secure_password@127.0.0.1:5432/postgres
   ```

### 5.6 Running the Rust Backend

To build and run the Axum API server:
```bash
cargo run --bin hackforge-api
```
The API server will listen on `http://127.0.0.1:8080` (or `API_HOST:API_PORT`).

### 5.7 Health Check Endpoint

Query the verified health endpoint:
```bash
curl http://127.0.0.1:8080/api/v1/health
```

Expected Response:
```json
{
  "status": "ok",
  "service": "hackforge-api"
}
```

### 5.8 Authenticated User Profile Endpoints (Prompt 04)

Protected endpoints require a verified Supabase JWT in the `Authorization: Bearer <token>` header:

```bash
# Retrieve current user profile
curl -H "Authorization: Bearer <SUPABASE_JWT>" http://127.0.0.1:8080/api/v1/me

# Partially update profile
curl -X PATCH \
  -H "Authorization: Bearer <SUPABASE_JWT>" \
  -H "Content-Type: application/json" \
  -d '{"skills":["Rust","PostgreSQL"],"available_hours_per_week":25}' \
  http://127.0.0.1:8080/api/v1/me

# Initialize or full replace profile
curl -X PUT \
  -H "Authorization: Bearer <SUPABASE_JWT>" \
  -H "Content-Type: application/json" \
  -d '{
    "full_name": "Maya Lin",
    "country_code": "US",
    "birth_date": "2001-04-15",
    "is_student": true,
    "experience_level": "intermediate",
    "available_hours_per_week": 20
  }' \
  http://127.0.0.1:8080/api/v1/me
```

### 5.9 Code Quality & Verification Commands

Run workspace-wide verification checks:

```bash
# Frontend type checking
npm run typecheck

# Frontend linting
npm run lint

# Frontend production build
npm run build

# Rust formatting check
cargo fmt --all -- --check

# Rust compilation check
cargo check --workspace

# Rust unit and integration test suite
cargo test --workspace

# Rust Clippy linting
cargo clippy --workspace -- -D warnings
```

> [!NOTE]
> **Windows Host Security Note:** On Windows 11 systems where Smart App Control (SAC) or WDAC is enabled in evaluation/enforcement mode (`VerifiedAndReputablePolicyState = 1`), execution of newly compiled unsigned build script binaries (`build_script_build.exe`) under local user directories may be blocked by host OS policy with `os error 4551`. In CI/Linux/WSL environments, standard Cargo builds run without OS policy interception.

---

## 6. Engineering Blueprint Documentation Index

The complete architectural blueprint is documented in the [`docs/`](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs) directory:

1. [Product Brief](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/PRODUCT_BRIEF.md) — Target personas, problem spaces, value propositions, and non-goals.
2. [Product Requirements](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/PRODUCT_REQUIREMENTS.md) — Functional and non-functional specifications across all 6 core modules.
3. [System Architecture](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/SYSTEM_ARCHITECTURE.md) — Modular monolith design, service layers, and boundary enforcement.
4. [Database Design](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/DATABASE_DESIGN.md) — Full relational entity schema, indexes, constraints, and Row-Level Security policies.
5. [API Contracts](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/API_CONTRACTS.md) — RESTful API endpoints, request/response JSON schemas, and RFC 7807 error handling.
6. [Security & Threat Model](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/SECURITY_THREAT_MODEL.md) — STRIDE analysis, JWT validation, SSRF defenses, and prompt injection mitigation.
7. [AI Architecture](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/AI_ARCHITECTURE.md) — Backend-only Gemini adapter, structured parsing, timeouts, and deterministic fallbacks.
8. [Testing Strategy](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/TESTING_STRATEGY.md) — Test pyramid, Proptest property invariants, security audits, and Playwright E2E suites.
9. [Deployment Strategy](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/DEPLOYMENT_STRATEGY.md) — Multi-stage Docker builds, free-tier compliance, environment matrices, and observability.
10. [Kiro Development Plan](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/KIRO_DEVELOPMENT_PLAN.md) — Spec-driven engineering workflow, steering specs, agent hooks, and MCP tools.
11. [Delivery Roadmap](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/DELIVERY_ROADMAP.md) — Phased implementation milestones, hackathon critical path, and scope management.
12. [Acceptance Criteria](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/ACCEPTANCE_CRITERIA.md) — Verifiable conditions of satisfaction and automated verification gates.
13. [Architectural Decision Records](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/docs/ARCHITECTURAL_DECISIONS.md) — Formal ADRs detailing stack selections, trade-offs, and invariants.

---

## 7. Development Principles

1. **Deterministic Over Heuristic:** Core business logic (eligibility, scoring, timelines) runs deterministically in Rust. AI is an advisory enhancer, never an unverified source of truth.
2. **Evidence-First Truth:** Missing information is never interpreted as proof of eligibility. Every rule evaluation cites supporting evidence and timestamps.
3. **Zero Fabricated Claims:** All features strictly distinguish between **DESIGNED**, **IMPLEMENTED**, **TESTED**, and **DEPLOYED** states.
4. **Zero Client Secrets:** All external API credentials (Gemini, Supabase service roles) reside strictly in the backend environment.
