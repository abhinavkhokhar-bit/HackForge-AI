# HackForge AI — Architectural Decision Records (ADRs)

> **Status: DESIGNED (Pre-Implementation Specification)**  
> *Notice: These ADRs document the architectural decisions governing HackForge AI. Decisions are binding for all subsequent implementation phases.*

---

## Index of Architectural Decisions

- [ADR-001: Rust Modular Monolith Architecture](#adr-001-rust-modular-monolith-architecture)
- [ADR-002: Next.js App Router for Frontend Client](#adr-002-nextjs-app-router-for-frontend-client)
- [ADR-003: Dual-Enforcement Database Authorization: Explicit Scoping & Transaction-Local RLS](#adr-003-dual-enforcement-database-authorization-explicit-scoping--transaction-local-rls)
- [ADR-004: Three-State Deterministic Eligibility Engine with Zero-Assumption Rule](#adr-004-three-state-deterministic-eligibility-engine-with-zero-assumption-rule)
- [ADR-005: Configurable Backend-Only Gemini AI Adapter with Deterministic Heuristic Fallback](#adr-005-configurable-backend-only-gemini-ai-adapter-with-deterministic-heuristic-fallback)
- [ADR-006: Curated Structured Ingestion over Automated Web Scraping for MVP](#adr-006-curated-structured-ingestion-over-automated-web-scraping-for-mvp)
- [ADR-007: Property-Based Testing via Proptest for Core Invariants](#adr-007-property-based-testing-via-proptest-for-core-invariants)
- [ADR-008: Deployment-Specific Supabase JWT Verification Strategy](#adr-008-deployment-specific-supabase-jwt-verification-strategy)
- [ADR-009: RFC 7807 Problem Details for Standardized Error Handling](#adr-009-rfc-7807-problem-details-for-standardized-error-handling)
- [ADR-010: SQLx Strategy for MVP: Runtime-Checked Queries with Typed Mappings](#adr-010-sqlx-strategy-for-mvp-runtime-checked-queries-with-typed-mappings)
- [ADR-011: Strict CORS Origin Validation via Header Predicate Function](#adr-011-strict-cors-origin-validation-via-header-predicate-function)

---

### ADR-001: Rust Modular Monolith Architecture
- **Status:** Accepted (DESIGNED)
- **Context:** We need a backend capable of sub-millisecond mathematical calculations, memory-safe concurrency, low infrastructure resource consumption, and rapid hackathon velocity without distributed systems complexity.
- **Decision:** Architect the backend as a single Rust modular monolith using `axum`, `tokio`, and `sqlx`. Organize domain code into discrete internal crates (`crates/eligibility`, `crates/matching`, `crates/strategy`, `crates/workspace`, `crates/persistence`).
- **Consequences:**
  - *Positive:* High throughput, negligible memory footprint (<50MB RAM), single Docker artifact deployment, zero network overhead between internal modules.
  - *Negative:* Rust has a steeper learning curve and slower build times compared to Node.js or Go. Mitigated by `cargo-chef` Docker caching and modular compilation.

---

### ADR-002: Next.js App Router for Frontend Client
- **Status:** Accepted (DESIGNED)
- **Context:** The frontend requires high-performance server-side rendering for public opportunity pages, dynamic client-side interactivity for workspaces, strong type safety, and an editorial Apple-inspired aesthetic.
- **Decision:** Use Next.js 15+ App Router with TypeScript, Tailwind CSS, shadcn/ui component primitives, and Zod boundary validation.
- **Consequences:**
  - *Positive:* Fast initial page load via React Server Components (RSC), seamless deployment on Vercel, rich accessible component ecosystem with shadcn/ui.
  - *Negative:* RSC mental model requires careful discipline separating server and client components.

---

### ADR-003: Dual-Enforcement Database Authorization: Explicit Scoping & Transaction-Local RLS
- **Status:** Accepted (DESIGNED)
- **Context:** In PostgreSQL, superusers and roles with `BYPASSRLS` bypass RLS unconditionally, even when `FORCE ROW LEVEL SECURITY` is set. Furthermore, session-level `SET` commands pollute connection pools, creating cross-user identity leaks.
- **Decision:** Implement a Dual-Enforcement model:
  1. *Application Layer:* All repository queries explicitly parameterize `WHERE user_id = $1` using the verified `sub` claim from the JWT.
  2. *Database Layer:* The backend connects using a dedicated non-privileged role (`hackforge_backend`) that lacks `BYPASSRLS` and `SUPERUSER`. User-scoped operations execute in transactions with:
     ```sql
     BEGIN;
     SET LOCAL ROLE authenticated;
     SELECT set_config('request.jwt.claim.sub', $1, true);
     -- Run queries...
     COMMIT;
     ```
  3. Setting `is_local = true` ensures configuration parameters are purged upon commit or rollback, preventing identity leakage across pooled connections.
- **Consequences:**
  - *Positive:* Mathematically impossible for one user's database session to leak to another user across pool checkouts. Full defense-in-depth against missing SQL filters.
  - *Negative:* User-scoped queries require transaction wrappers, introducing slight overhead. Mitigated by connection pooling.

---

### ADR-004: Three-State Deterministic Eligibility Engine with Zero-Assumption Rule
- **Status:** Accepted (DESIGNED)
- **Context:** Standard aggregators either ignore eligibility or employ probabilistic LLMs that hallucinate compliance, risking participant disqualification.
- **Decision:** Implement a deterministic eligibility engine in Rust returning strictly `ELIGIBLE`, `INELIGIBLE`, or `NEEDS_VERIFICATION`. Never interpret missing or ambiguous data as proof of eligibility. All evaluations must cite supporting evidence.
- **Consequences:**
  - *Positive:* 100% mathematically defensible, reproducible, and explainable results with zero hallucination.
  - *Negative:* Incomplete user profiles require explicit user action to clear `NEEDS_VERIFICATION` items before achieving `ELIGIBLE` status.

---

### ADR-005: Configurable Backend-Only Gemini AI Adapter with Deterministic Heuristic Fallback
- **Status:** Accepted (DESIGNED)
- **Context:** External AI APIs introduce latency, rate limits, network partitions, and potential cost spikes. Hardcoding a single model creates fragility.
- **Decision:** Encapsulate Gemini behind an abstract Rust trait `StrategyIntelligenceProvider`. Make the model configurable via `GEMINI_MODEL`, and require verification against Google's live Gemini model catalogue prior to integration. Apply an enforcement timeout of 6.0 seconds (canceling requests if the provider fails to respond). If the call fails or times out, seamlessly cascade to a rule-based deterministic fallback engine. Never expose API credentials to the client.
- **Consequences:**
  - *Positive:* Zero single-point-of-failure. The system works 100% offline or with zero AI credits.
  - *Negative:* Deterministic fallback templates are pre-defined and less dynamically personalized than live LLM outputs.

---

### ADR-006: Curated Structured Ingestion over Automated Web Scraping for MVP
- **Status:** Accepted (DESIGNED)
- **Context:** Web scraping hackathon portals (Devpost, Taikai, Unstop) is brittle, legally fraught, blocked by anti-bot protections, and yields messy, unverified text that damages user trust.
- **Decision:** Seed the initial platform using a curated, high-fidelity dataset of 20+ verified hackathons entered via validated JSON schemas with explicit rule excerpts and canonical source links.
- **Consequences:**
  - *Positive:* 100% data integrity, high confidence scores, zero IP blocking issues, clean demonstration data.
  - *Negative:* Requires manual curation effort for initial dataset expansion. Automated scraping deferred to Phase 2.

---

### ADR-007: Property-Based Testing via Proptest for Core Invariants
- **Status:** Accepted (DESIGNED)
- **Context:** Unit tests only verify hand-picked examples and frequently miss boundary conditions in complex multi-factor formulas and eligibility rules.
- **Decision:** Utilize `proptest` in Rust to test eligibility rules and match scoring formulas across thousands of pseudo-random inputs to verify invariant bounds.
- **Consequences:**
  - *Positive:* Mathematically proves invariant safety (e.g., score bounded in $[0, 100]$, missing data never yields `ELIGIBLE`).
  - *Negative:* Slightly longer test execution times during CI.

---

### ADR-008: Deployment-Specific Supabase JWT Verification Strategy
- **Status:** Accepted (DESIGNED)
- **Context:** Supabase Auth supports both symmetric HMAC-SHA256 (`HS256`) and asymmetric signing (`RS256`/`ES256`). Dynamically switching algorithms based on incoming token headers enables the Algorithm Confusion vulnerability.
- **Decision:** Configure the expected signing mode explicitly per deployment (`SUPABASE_JWT_SIGNING_MODE=symmetric` or `asymmetric`). The verifier accepts ONLY the configured algorithm and rejects any token attempting algorithm substitution. Never trust the token's `alg` header to select verification logic. Validate `iss`, `aud`, `exp`, `nbf`, and `sub`.
- **Consequences:**
  - *Positive:* Complete immunity to algorithm confusion attacks; exact compatibility with the target Supabase deployment.
  - *Negative:* Requires explicit environment configuration on deployment.

---

### ADR-009: RFC 7807 Problem Details for Standardized Error Handling
- **Status:** Accepted (DESIGNED)
- **Context:** Inconsistent API error structures complicate client-side error handling and make automated diagnostics difficult.
- **Decision:** Standardize all backend error responses on the IETF RFC 7807 "Problem Details for HTTP APIs" specification (`application/problem+json`).
- **Consequences:**
  - *Positive:* Unified client parsing, predictable error fields (`type`, `title`, `status`, `detail`, `instance`, `errors`), safe masking of internal stack traces.
  - *Neutral:* Minor boilerplate in Rust error-to-response mapping.

---

### ADR-010: SQLx Strategy for MVP: Runtime-Checked Queries with Typed Mappings
- **Status:** Accepted (DESIGNED)
- **Context:** SQLx compile-time query macros (`query!`, `query_as!`) provide static validation but require a live database connection or synchronized `sqlx-data.json` cache files. During rapid hackathon development with frequent schema updates, managing offline query cache files creates significant friction and breaks offline CI/CD builds.
- **Decision:** For the MVP, implement database repositories using runtime-checked SQLx queries with typed `FromRow` structs (e.g., `sqlx::query_as::<_, T>()`), backed by comprehensive automated integration test suites executed against a containerized or test database.
- **Consequences:**
  - *Positive:* Clean, instantaneous compilation in local development and CI without requiring a live database or `cargo sqlx prepare` workflows. High agility for schema iteration.
  - *Negative:* SQL syntax typos are caught during automated test execution rather than at `cargo check` compile time.

---

### ADR-011: Strict CORS Origin Validation via Header Predicate Function
- **Status:** Accepted (DESIGNED)
- **Context:** Permitting arbitrary preview domains via generic wildcards risks credential theft and cross-site scripting exposure when `allow_credentials` is active.
- **Decision:** Enforce CORS origin validation using a dedicated predicate function in Tower HTTP. The function strictly verifies scheme (`https`), exact match for production/local domains, and validated domain suffixes for preview environments. Never permit wildcard `*` with credentials.
- **Consequences:**
  - *Positive:* Secure dynamic preview branch support without opening the API to arbitrary rogue origins.
  - *Negative:* Preview host patterns must be registered in the predicate logic.
