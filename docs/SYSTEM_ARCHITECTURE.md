# HackForge AI — System Architecture

> **Status: PARTIALLY IMPLEMENTED (Prompt 02 Foundation, Prompt 03 Database Layer, Prompt 04 Auth & Identity Layer)**  
> *Notice: Repository foundation, database schema & RLS policies, Supabase JWT verification, Axum auth middleware, transaction identity scoping, and user profile endpoints (/api/v1/me) are IMPLEMENTED. Domain computation, AI adapters, and opportunity CRUD remain scheduled for subsequent prompts.*

---

## 1. Architectural Philosophy: The Modular Monolith

HackForge AI is architected as a **Rust Modular Monolith** with an integrated **Next.js 15+ App Router** client.

### 1.1 Why Not Microservices?
For early-stage products, competitive hackathons, and high-velocity engineering, microservices introduce severe anti-patterns:
- Network serialization latency and distributed transaction failures.
- Complex orchestration and duplicated data transfer models.
- Fragile service boundaries requiring multiple deployment targets.
- Substantial local development friction and slow CI/CD loops.

### 1.2 The Modular Monolith Invariants
Instead, HackForge AI unifies all backend capabilities within a single, high-performance Rust service compiled into a single binary:
- **Zero-Cost In-Memory Communication:** Domain modules communicate via strongly-typed Rust function calls and traits rather than distributed RPCs.
- **Strict Boundary Encapsulation:** Modules expose public service interfaces while encapsulating internal business logic, database queries, and data structures.
- **Fearless Concurrency:** Tokio-powered asynchronous runtimes ensure high I/O concurrency with low memory footprint.
- **Single Deployment Artifact:** The entire backend deploys as a lightweight (~35MB) distroless/slim Docker container.

---

## 2. High-Level Architecture Diagram

```mermaid
flowchart TD
    subgraph BrowserClient ["Client Layer (Next.js 15+ App Router)"]
        RSC["React Server Components (SSR)"]
        ClientHooks["Client Components (State, Interactive Forms)"]
        ZodParser["Zod Schema Validation Boundary"]
        TailwindShadcn["shadcn/ui + Tailwind CSS (Apple Minimalist)"]
    end

    subgraph SecurityPerimeter ["Security & Network Perimeter"]
        CDN["Vercel Edge / Cloudflare CDN"]
        TowerMiddleware["Tower HTTP Middleware Stack (Rust)"]
        RateLimiter["Token Bucket Rate Limiter (Governor)"]
        CorsGuard["Strict CORS & Security Headers Middleware"]
        AuthMiddleware["JWT Verification Middleware (Configurable HS256 / RS256 JWKS)"]
    end

    subgraph CoreEngine ["Backend Core (Rust Axum Monolith)"]
        Router["Axum HTTP Dispatcher"]
        
        subgraph DomainServices ["Domain Services (Business Logic)"]
            OpportunitySvc["Opportunity Service"]
            EligibilityEng["Deterministic Eligibility Engine"]
            MatchingEng["Explainable Matching Engine"]
            StrategySvc["Strategy Intelligence Service"]
            WorkspaceSvc["Execution Workspace Service"]
            EvidenceSvc["Evidence & Audit Service"]
        end

        subgraph IntegrationAdapters ["Integration Layer"]
            GeminiAdapter["Gemini API Client (Backend-Only)"]
            RuleFallbackEngine["Deterministic Rule Strategy Generator"]
        end

        subgraph DataAccessLayer ["Data Access Layer"]
            SQLxRepo["SQLx Typed Query Repositories"]
            TxManager["Database Transaction Manager (Dual Enforcement)"]
        end
    end

    subgraph PersistenceLayer ["Persistence Layer (PostgreSQL)"]
        SupabasePostgres[(Supabase PostgreSQL 16+)]
        RLSPolicies["Row-Level Security (RLS) Engine (FORCE RLS)"]
    end

    BrowserClient -->|HTTPS / REST| CDN
    CDN --> TowerMiddleware
    TowerMiddleware --> RateLimiter
    RateLimiter --> CorsGuard
    CorsGuard --> AuthMiddleware
    AuthMiddleware --> Router

    Router --> DomainServices
    StrategySvc --> GeminiAdapter
    GeminiAdapter -.->|Failure / Timeout| RuleFallbackEngine
    StrategySvc --> RuleFallbackEngine

    DomainServices --> DataAccessLayer
    DataAccessLayer --> SQLxRepo
    SQLxRepo --> TxManager
    TxManager -->|Scoped Transactions (set_config is_local=true)| RLSPolicies
    RLSPolicies --> SupabasePostgres
```

---

## 3. Layered Rust Backend Architecture

The backend repository is planned with distinct, clean architectural crates:

```
crates/
├── api/             # Axum handlers, routing, request/response DTOs, OpenAPI spec
├── core/            # Domain models, business logic traits, domain errors
├── eligibility/     # Deterministic 3-state evaluation logic & rules parser
├── matching/        # Mathematical compatibility algorithms & weights
├── strategy/        # AI orchestration, prompt engineering & deterministic fallbacks
├── workspace/       # Project roadmap, milestone tracker, checklist logic
├── evidence/        # Source citation verification & audit logging
└── persistence/     # SQLx queries, migrations, connection pool, RLS bindings
```

### 3.1 Transport & Handler Layer (`crates/api`)
- Handles HTTP protocol concerns, serialization/deserialization via `serde_json`.
- Maps domain errors to standard RFC 7807 Problem Details responses.
- Enforces request body size limits ($2\text{MB}$) to mitigate Denial-of-Service attacks.

### 3.2 Security & Middleware Layer
- **`tower_http::cors::CorsLayer`**: Strict origin validation using a dedicated header predicate function enforcing HTTPS, exact production matches, and authorized preview domain suffixes (`*.hackforge.dev`, `hackforge-*.vercel.app`). Arbitrary wildcards (`*`) and wildcard credentials are strictly prohibited.
- **`tower_http::trace::TraceLayer`**: Correlation ID injection (`x-request-id`) and structured logging with `tracing`.
- **JWT Middleware**: Validates incoming Bearer tokens using deployment-specific signing mode (`symmetric` vs `asymmetric`). Verifier strictly rejects algorithm substitution and never trusts the token's `alg` header. Enforces exact `iss`, `aud`, `exp`, `nbf`, and `sub` UUID claims.

### 3.3 Domain Logic Layer
- Pure, side-effect-free business logic whenever possible.
- The **Eligibility Engine** takes a `UserProfile` and `OpportunityRules` struct and returns a pure `EligibilityAssessment` result without database queries.
- The **Matching Engine** takes an `EligibilityAssessment`, `UserProfile`, and `Opportunity` and computes deterministic mathematical scores.

### 3.4 Integration & Fallback Layer
- **`GeminiClient`**: Encapsulates external HTTP calls to Google Gemini API using `reqwest`.
- Model name is configurable via `GEMINI_MODEL` and must be validated against Google's currently supported model catalogue before integration.
- Enforces an enforcement timeout of 6.0 seconds (canceling requests exceeding the limit) and zero retries on 429 to avoid latency spikes.
- When Gemini returns an error, times out, or yields malformed JSON, execution cascades seamlessly to `RuleFallbackEngine`, which generates structured strategy blueprints from deterministic heuristic templates.

### 3.5 Persistence Layer & SQLx Strategy (`crates/persistence`)
- Built on `sqlx::PgPool` connecting as dedicated role `hackforge_backend` (`NOSUPERUSER NOBYPASSRLS`).
- **SQLx Query Strategy:** For the MVP, repository operations will use **runtime-checked queries with typed `FromRow` mappings** (e.g. `sqlx::query_as::<_, T>()`), accompanied by comprehensive automated integration tests against a test database.
  - *Rationale:* Eliminates build friction caused by `sqlx-data.json` cache desynchronization during rapid hackathon schema iteration, allowing clean builds in CI and local machines without requiring a live database connection during `cargo check` or `cargo build`.
- **Dual-Enforcement Isolation:** All multi-tenant queries explicitly bind `user_id = $1` in application SQL using the verified `sub` claim, and run within transactions using `SET LOCAL ROLE authenticated;` and `SELECT set_config('request.jwt.claim.sub', $1, true);` to enforce database-level RLS with zero connection pool identity leakage.

---

## 4. Frontend Architecture (Next.js App Router)

### 4.1 Component Architecture & Rendering Strategy
- **React Server Components (RSC):** Utilized for initial opportunity directory listing, public opportunity details, and SEO-critical pages. Fetches data directly from the Rust backend via internal network calls.
- **Client Components (`'use client'`):** Utilized strictly for interactive islands:
  - Eligibility calculation drawer.
  - Interactive match factor breakdowns.
  - Strategy generation triggers with loading states.
  - Execution workspace drag-and-drop / checklist toggles.
- **Design System:** Custom UI components built on **shadcn/ui** and **Tailwind CSS**. Adheres to Apple-inspired editorial minimalism:
  - 8px grid system.
  - Neutral grayscale palette with high-contrast typography (Inter / SF Pro).
  - Explicit dark and light mode tokens.
  - Zero decorative clutter or distracting animations.

### 4.2 Frontend Boundary Validation
- All external API payloads are validated at the browser boundary using **Zod schemas**.
- No raw `any` types permitted. If the backend schema changes or returns unexpected fields, Zod fails fast with actionable console diagnostics.

---

## 5. End-to-End Data Flow

```mermaid
sequenceDiagram
    autonumber
    actor User as Competitor
    participant NextClient as Next.js Client
    participant AxumAPI as Rust Axum Backend
    participant EligEng as Eligibility Engine
    participant Gemini as Gemini AI API
    participant Fallback as Rule Fallback
    participant DB as PostgreSQL (Supabase)

    User->>NextClient: View Opportunity Details
    NextClient->>AxumAPI: GET /api/v1/opportunities/{id}
    AxumAPI->>DB: Query Opportunity + Sources + Rules
    DB-->>AxumAPI: Return Record
    AxumAPI-->>NextClient: 200 OK (Opportunity DTO)

    User->>NextClient: Click "Check Eligibility & Match"
    NextClient->>AxumAPI: POST /api/v1/opportunities/{id}/evaluate
    AxumAPI->>DB: Fetch User Profile
    DB-->>AxumAPI: User Profile Record
    AxumAPI->>EligEng: Evaluate(Profile, Rules)
    Note over EligEng: Deterministic Evaluation<br/>(ELIGIBLE / INELIGIBLE / NEEDS_VERIFICATION)
    EligEng-->>AxumAPI: Evaluation Result + Evidence Citations
    AxumAPI->>AxumAPI: Calculate Match Score(Profile, Opportunity, Evaluation)
    AxumAPI->>DB: Persist Assessment & Score
    AxumAPI-->>NextClient: 200 OK (Evaluation + Score Breakdown)

    User->>NextClient: Request Project Strategy Blueprint
    NextClient->>AxumAPI: POST /api/v1/projects/{id}/strategy/generate
    alt AI Available & Responds < 6s
        AxumAPI->>Gemini: POST Prompt (Strict JSON Schema)
        Gemini-->>AxumAPI: Valid Strategy JSON
    else AI Error / Timeout / Disabled
        AxumAPI->>Fallback: Generate Heuristic Strategy Template
        Fallback-->>AxumAPI: Deterministic Strategy Record
    end
    AxumAPI->>DB: Save Strategy to Project
    AxumAPI-->>NextClient: 200 OK (Strategy Blueprint)
```
