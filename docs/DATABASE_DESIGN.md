# HackForge AI — Database Design & Data Model

> **Status: IMPLEMENTED & TESTED (Prompt 03 Foundation)**  
> *Notice: Versioned migrations (0001–0004), least-privilege role model (`hackforge_backend`), and RLS policies are IMPLEMENTED in `apps/api/migrations/`. Verification test suites executed cleanly against PostgreSQL 16 with zero test failures. Application features and JWT verification middleware remain scheduled for subsequent prompts.*

---

## 1. Overview & Data Invariants

HackForge AI utilizes **PostgreSQL 16+** hosted on Supabase infrastructure. The data model is strictly typed, heavily constrained, and protected by **Row-Level Security (RLS)** policies with transaction-local context isolation.

### 1.1 Data Invariants
1. **Immutable Auditability:** Audit events and verification snapshots cannot be updated or deleted.
2. **Strict Foreign Key Constraints:** All relations enforce explicit referential integrity with appropriate `ON DELETE CASCADE` or `ON DELETE RESTRICT` actions.
3. **UTC Timestamps:** All temporal columns use `TIMESTAMPTZ` and default to `NOW()`.
4. **UUID Identifiers:** All primary keys utilize RFC 4122 v4 UUIDs generated via `gen_random_uuid()`.
5. **No Blind JSON Columns:** JSONB is restricted to structured arrays with validated schemas (e.g., skill tags, checklist items). Core domain logic resides in dedicated relational columns.

---

## 2. PostgreSQL RLS & Backend Identity Architecture

### 2.1 The Connection Pool & RLS Bypass Reality
In standard Supabase setups, browser client queries reach PostgreSQL via PostgREST, which automatically validates the Supabase JWT and sets `request.jwt.claim.sub`.

In **HackForge AI**, however, all database queries originate from the **Rust Axum backend** via an asynchronous connection pool (`sqlx::PgPool`) connected through Supabase's transaction pooler (Supavisor / PgBouncer). Relying on default Supabase assumptions introduces critical security hazards:

1. **The BYPASSRLS / Superuser Bypass Reality:**
   > [!CRITICAL]
   > In PostgreSQL, **superusers and roles with the `BYPASSRLS` attribute bypass Row-Level Security policies unconditionally**, **even when `FORCE ROW LEVEL SECURITY` is enabled on the table.**  
   > `FORCE ROW LEVEL SECURITY` only overrides the default table-owner exemption; it does **NOT** neutralize `BYPASSRLS` or superuser privileges. Therefore, if the backend connects using a privileged role such as `postgres` or `service_role`, RLS is rendered completely inert.
2. **The Connection Pool Identity Leak Hazard:**
   If the backend executes session-level settings such as `SET request.jwt.claim.sub = 'user-123'`, this setting persists on the physical TCP connection. When that connection is returned to the pool and checked out by a subsequent request belonging to `user-456`, `user-456` would inherit `user-123`'s database identity across pool checkouts.

### 2.2 Dedicated Backend Role & Least-Privilege Provisioning

To ensure RLS functions as a genuine security boundary, the Rust backend connects using a dedicated, non-privileged database role (`hackforge_backend`).

#### Two-Stage Role Provisioning (No Committed Credentials)

To eliminate hardcoded credentials and default password hazards, role creation is decoupled from credential assignment:

1. **Schema Migration (`20261126000001_roles_and_extensions.sql`):**  
   The migration creates `hackforge_backend` with `NOLOGIN` and least-privilege attributes. No password is ever committed in migrations or source code:
   ```sql
   IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'hackforge_backend') THEN
       CREATE ROLE hackforge_backend WITH NOLOGIN
           NOSUPERUSER 
           NOBYPASSRLS 
           NOCREATEDB 
           NOCREATEROLE 
           NOINHERIT;
   END IF;

   -- Permit hackforge_backend to switch into authenticated and anon roles within transactions
   GRANT authenticated TO hackforge_backend;
   GRANT anon TO hackforge_backend;

   -- Minimum schema grants
   GRANT CONNECT ON DATABASE postgres TO hackforge_backend;
   GRANT USAGE ON SCHEMA public TO hackforge_backend, authenticated, anon;
   GRANT USAGE ON SCHEMA auth TO hackforge_backend, authenticated;
   GRANT SELECT ON auth.users TO hackforge_backend, authenticated;
   REVOKE ALL ON ALL TABLES IN SCHEMA public FROM public;
   REVOKE CREATE ON SCHEMA public FROM PUBLIC;
   REVOKE CREATE ON SCHEMA public FROM hackforge_backend;
   ```

2. **Out-of-Band Administrative Provisioning:**  
   During local environment setup, CI pipeline initialization, or production deployment via Terraform / secrets manager, an administrative superuser (`postgres`) provisions login capability and a high-entropy password:
   ```sql
   -- Local development provisioning
   ALTER ROLE hackforge_backend WITH LOGIN PASSWORD 'local_dev_secure_password';

   -- Production / Supabase infrastructure provisioning (via IaC / Secret Manager)
   ALTER ROLE hackforge_backend WITH LOGIN PASSWORD 'prod_vault_generated_high_entropy_secret';
   ```

#### Membership in `anon` and `authenticated` Roles

PostgreSQL requires the active session role to be a member of the target role when executing `SET LOCAL ROLE <role>`. Therefore, `hackforge_backend` is granted:
- `GRANT authenticated TO hackforge_backend;` — Allows switching to `authenticated` within authenticated API transactions (`set_transaction_identity`).
- `GRANT anon TO hackforge_backend;` — Allows switching to `anon` within public unauthenticated catalog transactions (`set_anonymous_transaction_identity`).

Neither `anon` nor `authenticated` possesses `SUPERUSER` or `BYPASSRLS`. `anon` possesses strictly read-only access to published opportunity catalog records and zero access to private user tables.

#### Credential Rotation & Connection Pool Restart

When rotating credentials for `hackforge_backend`:
1. Administrative role executes `ALTER ROLE hackforge_backend WITH PASSWORD '<new_secret>';`.
2. The secrets manager / `.env` is updated with the new `DATABASE_URL`.
3. The Axum API service instances are restarted (or connection pool drained and re-created) to establish new connections authenticated with the rotated password. Existing transactions complete gracefully.

### 2.3 Recommended Dual-Enforcement Architecture

HackForge AI enforces data isolation through a **Dual-Enforcement Model**:

```mermaid
flowchart TD
    subgraph ClientReq ["Incoming Request"]
        JWT["Bearer Token (Supabase JWT)"]
    end

    subgraph AxumServer ["Rust Axum Backend"]
        JWTExtractor["JWT Auth Extractor<br/>(Cryptographically validates JWT & extracts sub)"]
        ExplicitSQL["Repository Query with Explicit User ID<br/>WHERE user_id = $1"]
        TxManager["SQLx Transaction Manager"]
    end

    subgraph SupavisorPool ["Supavisor / PgBouncer (Transaction Mode)"]
        PoolConn["Pooled PostgreSQL Connection (Role: hackforge_backend)"]
    end

    subgraph PostgresEngine ["PostgreSQL 16+ Engine"]
        BeginTx["BEGIN Transaction"]
        SetRole["SET LOCAL ROLE authenticated;"]
        SetConfig["SELECT set_config('request.jwt.claim.sub', $1, true);"]
        RLSEval["Evaluate RLS Policies (FORCE RLS, NOBYPASSRLS Role)"]
        ExecQuery["Execute Parameterized SQL"]
        CommitTx["COMMIT / ROLLBACK (Clears all transaction-local state)"]
    end

    JWT --> JWTExtractor
    JWTExtractor --> ExplicitSQL
    ExplicitSQL --> TxManager
    TxManager --> PoolConn
    PoolConn --> BeginTx
    BeginTx --> SetRole
    SetRole --> SetConfig
    SetConfig --> RLSEval
    RLSEval --> ExecQuery
    ExecQuery --> CommitTx
```

#### Layer 1: Application-Level Explicit Scoping (Primary Line of Defense)
Every mutating and user-scoped repository function in Rust takes an explicit, cryptographically verified `user_id: Uuid` extracted directly from the verified JWT `sub` claim. All SQL queries explicitly parameterize `WHERE user_id = $1`. Client-supplied user IDs or parameters are **never** trusted as proof of identity.

#### Layer 2: Transaction-Local Database RLS (Defense-in-Depth)
For defense-in-depth against accidental omission of a WHERE clause in application code:
1. Tables enable `ALTER TABLE ... FORCE ROW LEVEL SECURITY;` to ensure table owners also obey RLS.
2. User-scoped operations execute within an explicit `sqlx::Transaction`:
   ```sql
   BEGIN;
   SET LOCAL ROLE authenticated;
   SELECT set_config('request.jwt.claim.sub', '<verified_user_uuid>', true);
   -- Run user-scoped repository queries...
   COMMIT;
   ```
3. **Transaction-Local Isolation (`is_local = true`):** The third argument to `set_config` is strictly set to `true`. This ensures the configuration parameter is scoped exclusively to the active transaction block. Upon `COMMIT` or `ROLLBACK`, PostgreSQL automatically discards the setting, returning the connection to the pool in a clean state with zero residual user identity.

---

## 3. Entity-Relationship Model

```mermaid
erDiagram
    users ||--|| user_profiles : "has"
    users ||--o{ saved_opportunities : "bookmarks"
    users ||--o{ eligibility_assessments : "receives"
    users ||--o{ match_scores : "evaluates"
    users ||--o{ project_profiles : "owns"
    users ||--o{ audit_events : "generates"

    opportunities ||--o{ opportunity_sources : "cites"
    opportunities ||--o{ eligibility_rules : "defines"
    opportunities ||--o{ saved_opportunities : "saved_in"
    opportunities ||--o{ eligibility_assessments : "targeted_by"
    opportunities ||--o{ match_scores : "scored_for"
    opportunities ||--o{ project_profiles : "associated_with"

    eligibility_rules ||--o{ requirement_evidence : "substantiated_by"
    opportunity_sources ||--o{ requirement_evidence : "extracted_from"

    project_profiles ||--|| strategy_plans : "contains"
    project_profiles ||--o{ milestones : "tracks"
    project_profiles ||--o{ submission_checklists : "verifies"
```

---

## 4. Complete SQL DDL Schema Specifications

### 4.1 `user_profiles`
- **Purpose:** Stores demographic, educational, and technical competencies for eligibility and matching.
- **Ownership:** Foreign key to `auth.users(id)`.

```sql
CREATE TABLE public.user_profiles (
    user_id UUID PRIMARY KEY REFERENCES auth.users(id) ON DELETE CASCADE,
    full_name TEXT NOT NULL,
    country_code VARCHAR(2) NOT NULL, -- ISO 3166-1 alpha-2
    residence_region TEXT,
    birth_date DATE NOT NULL,
    is_student BOOLEAN NOT NULL DEFAULT FALSE,
    academic_institution TEXT,
    graduation_year INT,
    degree_level TEXT CHECK (degree_level IN ('high_school', 'undergraduate', 'masters', 'phd', 'bootcamp', 'none')),
    skills TEXT[] NOT NULL DEFAULT '{}',
    primary_technologies TEXT[] NOT NULL DEFAULT '{}',
    experience_level TEXT NOT NULL CHECK (experience_level IN ('beginner', 'intermediate', 'advanced', 'expert')),
    available_hours_per_week INT NOT NULL DEFAULT 15 CHECK (available_hours_per_week >= 0 AND available_hours_per_week <= 120),
    portfolio_url TEXT,
    github_handle TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_user_profiles_country ON public.user_profiles(country_code);
CREATE INDEX idx_user_profiles_skills ON public.user_profiles USING GIN(skills);
ALTER TABLE public.user_profiles ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.user_profiles FORCE ROW LEVEL SECURITY;
```

### 4.2 `opportunities`
- **Purpose:** Curated catalog of hackathons, grants, and developer bounties.

```sql
CREATE TABLE public.opportunities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    slug TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    organization_name TEXT NOT NULL,
    short_description TEXT NOT NULL,
    full_description TEXT NOT NULL,
    format TEXT NOT NULL CHECK (format IN ('online', 'in_person', 'hybrid')),
    location_city TEXT,
    location_country_code VARCHAR(2),
    total_prize_pool_usd NUMERIC(12, 2) NOT NULL DEFAULT 0.00,
    registration_start_at TIMESTAMPTZ NOT NULL,
    submission_deadline_at TIMESTAMPTZ NOT NULL,
    event_start_at TIMESTAMPTZ NOT NULL,
    event_end_at TIMESTAMPTZ NOT NULL,
    is_featured BOOLEAN NOT NULL DEFAULT FALSE,
    status TEXT NOT NULL CHECK (status IN ('draft', 'published', 'active', 'submission_closed', 'archived', 'cancelled')),
    verified_at TIMESTAMPTZ,
    verified_by TEXT,
    confidence_score NUMERIC(3, 2) NOT NULL DEFAULT 1.00 CHECK (confidence_score >= 0.0 AND confidence_score <= 1.0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_opportunity_dates CHECK (submission_deadline_at <= event_end_at)
);

CREATE INDEX idx_opportunities_status_deadline ON public.opportunities(status, submission_deadline_at);
CREATE INDEX idx_opportunities_format ON public.opportunities(format);
CREATE INDEX idx_opportunities_prize ON public.opportunities(total_prize_pool_usd DESC);
ALTER TABLE public.opportunities ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.opportunities FORCE ROW LEVEL SECURITY;
```

#### 4.2.1 Canonical Opportunity Status Model

HackForge AI enforces a closed, six-state lifecycle for all opportunities:

| Status | Public catalog visible? | Public detail visible? | Public child evidence visible? | Semantic Definition & Privacy Boundary |
| :--- | :--- | :--- | :--- | :--- |
| `draft` | **No** | **No** | **No** | Internal curator staging. Never exposed to public or competitors. |
| `published` | **Yes** | **Yes** | **Yes** | Formally published event; announced or upcoming; open for discovery. |
| `active` | **Yes** | **Yes** | **Yes** | Live event with active registrations and open submissions. |
| `submission_closed` | **Yes** | **Yes** | **Yes** | Submission deadline passed / under judging. Catalog, rubrics, and criteria remain visible as reference benchmarks. |
| `cancelled` | **No** | **No** | **No** | Disqualified or cancelled events. Strictly suppressed from public discovery. |
| `archived` | **No** | **No** | **No** | Deprecated, stale, or retracted opportunities. Concealed from public view to prevent competitor reliance on outdated terms. |

> [!IMPORTANT]
> **Privacy Invariant:** `draft`, `cancelled`, and `archived` opportunities are NEVER publicly visible through the public catalog, detail routes, or linked sources/evidence. RLS policies and application queries enforce identical fail-closed suppression.

### 4.3 `opportunity_sources`
- **Purpose:** Official canonical URLs, rulebooks, terms of service, and announcements.

```sql
CREATE TABLE public.opportunity_sources (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE CASCADE,
    source_type TEXT NOT NULL CHECK (source_type IN ('official_rules', 'portal_page', 'tos', 'sponsor_guide', 'announcement')),
    canonical_url TEXT NOT NULL,
    source_title TEXT NOT NULL,
    source_publisher TEXT,
    retrieved_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    content_hash TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_opportunity_sources_opp ON public.opportunity_sources(opportunity_id);
ALTER TABLE public.opportunity_sources ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.opportunity_sources FORCE ROW LEVEL SECURITY;
```

### 4.4 `eligibility_rules` & `requirement_evidence`
- **Purpose:** Atomic rules governing eligibility, substantiated by verbatim text and source links.

```sql
CREATE TABLE public.eligibility_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE CASCADE,
    rule_category TEXT NOT NULL CHECK (rule_category IN (
        'country_restriction', 'age_limit', 'student_status', 
        'team_size', 'format_attendance', 'hardware_software', 
        'prior_code_ip', 'custom'
    )),
    rule_operator TEXT NOT NULL CHECK (rule_operator IN ('equals', 'not_equals', 'in_set', 'not_in_set', 'gte', 'lte', 'between', 'boolean_flag')),
    expected_value JSONB NOT NULL,
    is_mandatory BOOLEAN NOT NULL DEFAULT TRUE,
    description TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE public.requirement_evidence (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    eligibility_rule_id UUID NOT NULL REFERENCES public.eligibility_rules(id) ON DELETE CASCADE,
    source_id UUID NOT NULL REFERENCES public.opportunity_sources(id) ON DELETE RESTRICT,
    verbatim_text TEXT NOT NULL,
    section_reference TEXT,
    confidence_level TEXT NOT NULL CHECK (confidence_level IN ('high', 'medium', 'low', 'unconfirmed')),
    verified_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_eligibility_rules_opp ON public.eligibility_rules(opportunity_id);
CREATE INDEX idx_requirement_evidence_rule ON public.requirement_evidence(eligibility_rule_id);
ALTER TABLE public.eligibility_rules ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.eligibility_rules FORCE ROW LEVEL SECURITY;
ALTER TABLE public.requirement_evidence ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.requirement_evidence FORCE ROW LEVEL SECURITY;
```

### 4.5 `eligibility_assessments` & `match_scores`
- **Purpose:** User-specific evaluation records.
- **Privacy & Snapshot Architecture (Prompt 06.1):** 
  - `profile_snapshot` uses `PrivacyProfileSnapshot` storing only anonymized, evaluation-critical fields: `country_code`, `derived_age_years` (integer, calculated at evaluation time), `is_student`, `graduation_year`, `degree_level`, `experience_level`, and `evaluated_skill_count`.
  - PII such as full legal name, exact birth date, academic institution name, portfolio URL, and GitHub handle are strictly stripped to prevent unnecessary persistence of sensitive user data.
  - `detailed_findings` stores an array of `RequirementFinding` objects with structured `evidence_status` (`VERIFIED_FRESH`, `MISSING_EVIDENCE`, `STALE_EVIDENCE`, `LOW_CONFIDENCE`, `INVALID_SOURCE`, `CONTRADICTORY_EVIDENCE`) and citations referencing verified, active `opportunity_sources`.

```sql
CREATE TABLE public.eligibility_assessments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE CASCADE,
    status TEXT NOT NULL CHECK (status IN ('ELIGIBLE', 'INELIGIBLE', 'NEEDS_VERIFICATION')),
    summary_reason TEXT NOT NULL,
    detailed_findings JSONB NOT NULL,
    evaluated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    profile_snapshot JSONB NOT NULL,
    CONSTRAINT uq_user_opportunity_assessment UNIQUE(user_id, opportunity_id)
);

CREATE TABLE public.match_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE CASCADE,
    overall_score NUMERIC(5, 2) NOT NULL CHECK (overall_score >= 0.0 AND overall_score <= 100.0),
    skills_score NUMERIC(5, 2) NOT NULL,
    eligibility_score NUMERIC(5, 2) NOT NULL,
    time_commitment_score NUMERIC(5, 2) NOT NULL,
    portfolio_score NUMERIC(5, 2) NOT NULL,
    contributing_factors JSONB NOT NULL,
    calculated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    coverage_percentage NUMERIC(5, 2) NOT NULL DEFAULT 100.00 CHECK (coverage_percentage >= 0.0 AND coverage_percentage <= 100.0),
    confidence_level TEXT NOT NULL DEFAULT 'HIGH' CHECK (confidence_level IN ('HIGH', 'MEDIUM', 'LOW')),
    algorithm_version TEXT NOT NULL DEFAULT '1.0.0',
    eligibility_status TEXT NOT NULL DEFAULT 'NOT_ASSESSED' CHECK (eligibility_status IN ('ELIGIBLE', 'INELIGIBLE', 'NEEDS_VERIFICATION', 'NOT_ASSESSED')),
    is_actionable BOOLEAN NOT NULL DEFAULT TRUE,
    action_recommendation TEXT NOT NULL DEFAULT '',
    CONSTRAINT uq_user_opportunity_match UNIQUE(user_id, opportunity_id)
);

CREATE INDEX idx_eligibility_assessments_lookup ON public.eligibility_assessments(user_id, opportunity_id);
CREATE INDEX idx_match_scores_ranking ON public.match_scores(user_id, overall_score DESC);
CREATE INDEX idx_match_scores_user_time ON public.match_scores(user_id, calculated_at DESC);
ALTER TABLE public.eligibility_assessments ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.eligibility_assessments FORCE ROW LEVEL SECURITY;
ALTER TABLE public.match_scores ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.match_scores FORCE ROW LEVEL SECURITY;
```

### 4.6 `saved_opportunities`, `project_profiles`, `strategy_plans`, `milestones`, `submission_checklists`
- **Purpose:** Execution workspace and user project cockpit.

```sql
CREATE TABLE public.saved_opportunities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE CASCADE,
    notes TEXT,
    priority TEXT NOT NULL DEFAULT 'medium' CHECK (priority IN ('low', 'medium', 'high', 'critical')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_saved_user_opp UNIQUE(user_id, opportunity_id)
);

CREATE TABLE public.project_profiles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE RESTRICT,
    title TEXT NOT NULL,
    tagline TEXT,
    repository_url TEXT,
    deployment_url TEXT,
    demo_video_url TEXT,
    current_phase TEXT NOT NULL DEFAULT 'planning' CHECK (current_phase IN ('planning', 'building', 'testing', 'submitting', 'completed')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE public.strategy_plans (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL UNIQUE REFERENCES public.project_profiles(id) ON DELETE CASCADE,
    concept_summary TEXT NOT NULL,
    target_tracks TEXT[] NOT NULL DEFAULT '{}',
    differentiation_points TEXT[] NOT NULL DEFAULT '{}',
    recommended_tech_stack JSONB NOT NULL,
    mvp_scope_definition JSONB NOT NULL,
    generation_source TEXT NOT NULL CHECK (generation_source IN ('gemini_ai', 'deterministic_fallback')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE public.milestones (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES public.project_profiles(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    description TEXT,
    stage_category TEXT NOT NULL CHECK (stage_category IN ('foundation', 'core_build', 'polish_qa', 'submission_prep')),
    is_completed BOOLEAN NOT NULL DEFAULT FALSE,
    due_at TIMESTAMPTZ NOT NULL,
    completed_at TIMESTAMPTZ,
    sort_order INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE public.submission_checklists (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES public.project_profiles(id) ON DELETE CASCADE,
    item_key TEXT NOT NULL,
    item_label TEXT NOT NULL,
    is_required BOOLEAN NOT NULL DEFAULT TRUE,
    is_verified BOOLEAN NOT NULL DEFAULT FALSE,
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_project_checklist_item UNIQUE(project_id, item_key)
);

CREATE TABLE public.audit_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    actor_id UUID REFERENCES auth.users(id) ON DELETE SET NULL,
    action_type TEXT NOT NULL,
    resource_type TEXT NOT NULL,
    resource_id UUID NOT NULL,
    payload JSONB NOT NULL,
    ip_address INET,
    user_agent TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

ALTER TABLE public.saved_opportunities ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.saved_opportunities FORCE ROW LEVEL SECURITY;
ALTER TABLE public.project_profiles ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.project_profiles FORCE ROW LEVEL SECURITY;
ALTER TABLE public.strategy_plans ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.strategy_plans FORCE ROW LEVEL SECURITY;
ALTER TABLE public.milestones ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.milestones FORCE ROW LEVEL SECURITY;
ALTER TABLE public.submission_checklists ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.submission_checklists FORCE ROW LEVEL SECURITY;
ALTER TABLE public.audit_events ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.audit_events FORCE ROW LEVEL SECURITY;
```

---

## 5. Row-Level Security Policies & Identity Resolution

```sql
-- Helper function to safely read transaction context
-- Extracts the verified UUID from transaction-local configuration
CREATE OR REPLACE FUNCTION public.current_user_id() RETURNS UUID AS $$
BEGIN
    RETURN NULLIF(current_setting('request.jwt.claim.sub', true), '')::UUID;
EXCEPTION WHEN OTHERS THEN
    RETURN NULL;
END;
$$ LANGUAGE plpgsql STABLE SECURITY DEFINER;

-- 1. Public catalog access
-- Child records (sources, rules, evidence) are publicly readable ONLY when their parent opportunity has an approved public status
CREATE POLICY "Public opportunities viewable by all" ON public.opportunities
    FOR SELECT TO anon, authenticated
    USING (status IN ('published', 'active', 'submission_closed'));

CREATE POLICY "Public sources viewable for public opportunities" ON public.opportunity_sources
    FOR SELECT TO anon, authenticated
    USING (EXISTS (
        SELECT 1 FROM public.opportunities o
        WHERE o.id = opportunity_id
          AND o.status IN ('published', 'active', 'submission_closed')
    ));

CREATE POLICY "Public rules viewable for public opportunities" ON public.eligibility_rules
    FOR SELECT TO anon, authenticated
    USING (EXISTS (
        SELECT 1 FROM public.opportunities o
        WHERE o.id = opportunity_id
          AND o.status IN ('published', 'active', 'submission_closed')
    ));

CREATE POLICY "Public evidence viewable for public opportunities" ON public.requirement_evidence
    FOR SELECT TO anon, authenticated
    USING (EXISTS (
        SELECT 1 FROM public.eligibility_rules r
        JOIN public.opportunities o ON o.id = r.opportunity_id
        WHERE r.id = eligibility_rule_id
          AND o.status IN ('published', 'active', 'submission_closed')
    ));

-- 2. Database-Enforced Administrative Authorization (Migration 0006 & Prompt 05.4 Hardening)
-- Function for validating transaction-local admin context:
CREATE OR REPLACE FUNCTION public.is_admin_transaction()
RETURNS boolean
LANGUAGE sql
STABLE
SECURITY DEFINER
SET search_path = public, pg_temp
AS $$
  SELECT 
    NULLIF(current_setting('request.jwt.claim.sub', true), '') IS NOT NULL
    AND current_setting('request.jwt.claim.role', true) IN ('admin', 'curator');
$$;

-- Note on Rust Application-Layer Hardening (Prompt 05.4):
-- In the backend application, `set_admin_transaction_identity` is restricted to `pub(crate)`
-- and strictly requires a cryptographically verified `&AdminIdentity` proof token.
-- `AdminIdentity` has private fields and no public constructor from arbitrary UUIDs,
-- preventing ordinary user handlers from establishing administrative transaction context.
-- All 59 PostgreSQL security and lifecycle assertions pass with exit code 0.

-- Administrative write policies requiring is_admin_transaction() == true:
CREATE POLICY admin_manage_opportunities ON public.opportunities
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

CREATE POLICY backend_read_published_opportunities ON public.opportunities
    FOR SELECT TO hackforge_backend
    USING (status IN ('published', 'active', 'submission_closed'));

CREATE POLICY admin_manage_sources ON public.opportunity_sources
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

CREATE POLICY backend_read_published_sources ON public.opportunity_sources
    FOR SELECT TO hackforge_backend
    USING (EXISTS (SELECT 1 FROM public.opportunities o WHERE o.id = opportunity_sources.opportunity_id AND o.status IN ('published', 'active', 'submission_closed')));

CREATE POLICY admin_manage_rules ON public.eligibility_rules
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

CREATE POLICY backend_read_published_rules ON public.eligibility_rules
    FOR SELECT TO hackforge_backend
    USING (EXISTS (SELECT 1 FROM public.opportunities o WHERE o.id = eligibility_rules.opportunity_id AND o.status IN ('published', 'active', 'submission_closed')));

CREATE POLICY admin_manage_evidence ON public.requirement_evidence
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

CREATE POLICY backend_read_published_evidence ON public.requirement_evidence
    FOR SELECT TO hackforge_backend
    USING (
        (opportunity_id IS NOT NULL AND EXISTS (SELECT 1 FROM public.opportunities o WHERE o.id = requirement_evidence.opportunity_id AND o.status IN ('published', 'active', 'submission_closed')))
        OR (eligibility_rule_id IS NOT NULL AND EXISTS (SELECT 1 FROM public.eligibility_rules r JOIN public.opportunities o ON o.id = r.opportunity_id WHERE r.id = requirement_evidence.eligibility_rule_id AND o.status IN ('published', 'active', 'submission_closed')))
    );

-- 3. User Profile Isolation
CREATE POLICY "Users access own profile" ON public.user_profiles
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

-- 4. Assessments & Matches (Migration 0004 & Migration 0007 Hardening)
CREATE POLICY "Users access own assessments" ON public.eligibility_assessments
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

CREATE POLICY "Backend user manages own assessments" ON public.eligibility_assessments
    FOR ALL TO hackforge_backend
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

CREATE POLICY "Admin manages all assessments" ON public.eligibility_assessments
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

CREATE POLICY "Users access own match scores" ON public.match_scores
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

CREATE POLICY "Users manage saved opportunities" ON public.saved_opportunities
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

-- 4. Projects and child entities
CREATE POLICY "Users manage own projects" ON public.project_profiles
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

CREATE POLICY "Users manage project strategies" ON public.strategy_plans
    FOR ALL TO authenticated
    USING (EXISTS (SELECT 1 FROM public.project_profiles p WHERE p.id = project_id AND p.user_id = public.current_user_id()))
    WITH CHECK (EXISTS (SELECT 1 FROM public.project_profiles p WHERE p.id = project_id AND p.user_id = public.current_user_id()));

CREATE POLICY "Users manage project milestones" ON public.milestones
    FOR ALL TO authenticated
    USING (EXISTS (SELECT 1 FROM public.project_profiles p WHERE p.id = project_id AND p.user_id = public.current_user_id()))
    WITH CHECK (EXISTS (SELECT 1 FROM public.project_profiles p WHERE p.id = project_id AND p.user_id = public.current_user_id()));

CREATE POLICY "Users manage project checklists" ON public.submission_checklists
    FOR ALL TO authenticated
    USING (EXISTS (SELECT 1 FROM public.project_profiles p WHERE p.id = project_id AND p.user_id = public.current_user_id()))
    WITH CHECK (EXISTS (SELECT 1 FROM public.project_profiles p WHERE p.id = project_id AND p.user_id = public.current_user_id()));

-- 5. Audit log: append-only, users view own actions
CREATE POLICY "Users view own audit records" ON public.audit_events
    FOR SELECT TO authenticated
    USING (actor_id = public.current_user_id());
```

---

## 6. Concrete Test Specifications for PostgreSQL RLS Isolation

> **Status: DESIGNED (TESTED: NO)**  
> *Notice: These tests specify the exact test scenarios to be implemented and executed against a test database in Phase 1. They have not yet been executed.*

```rust
// tests/rls_isolation_spec.rs (Design Specification - TESTED: NO)

#[cfg(test)]
mod rls_security_tests {
    use super::*;

    // Test 1: User A cannot read User B's records
    #[tokio::test]
    async fn test_user_a_cannot_read_user_b_records() {
        let pool = setup_test_db_pool().await;
        let user_a = Uuid::new_v4();
        let user_b = Uuid::new_v4();
        let project_b_id = Uuid::new_v4();

        // Seed Project for User B
        let mut tx_b = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE authenticated").execute(&mut *tx_b).await.unwrap();
        sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
            .bind(user_b.to_string())
            .execute(&mut *tx_b).await.unwrap();
        sqlx::query("INSERT INTO project_profiles (id, user_id, opportunity_id, title) VALUES ($1, $2, $3, $4)")
            .bind(project_b_id).bind(user_b).bind(test_opp_id()).bind("User B Confidential Project")
            .execute(&mut *tx_b).await.unwrap();
        tx_b.commit().await.unwrap();

        // User A attempts to SELECT User B's project
        let mut tx_a = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE authenticated").execute(&mut *tx_a).await.unwrap();
        sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
            .bind(user_a.to_string())
            .execute(&mut *tx_a).await.unwrap();
        let rows = sqlx::query("SELECT * FROM project_profiles WHERE id = $1")
            .bind(project_b_id)
            .fetch_all(&mut *tx_a).await.unwrap();
        
        assert_eq!(rows.len(), 0, "Security Violation: User A was able to read User B's project record");
        tx_a.commit().await.unwrap();
    }

    // Test 2: User A cannot update or delete User B's records
    #[tokio::test]
    async fn test_user_a_cannot_update_or_delete_user_b_records() {
        let pool = setup_test_db_pool().await;
        let user_a = Uuid::new_v4();
        let user_b = Uuid::new_v4();
        let project_b_id = create_test_project_for_user(&pool, user_b).await;

        let mut tx_a = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE authenticated").execute(&mut *tx_a).await.unwrap();
        sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
            .bind(user_a.to_string())
            .execute(&mut *tx_a).await.unwrap();

        let update_res = sqlx::query("UPDATE project_profiles SET title = 'Tampered' WHERE id = $1")
            .bind(project_b_id)
            .execute(&mut *tx_a).await.unwrap();
        assert_eq!(update_res.rows_affected(), 0, "Security Violation: User A updated User B's project");

        let delete_res = sqlx::query("DELETE FROM project_profiles WHERE id = $1")
            .bind(project_b_id)
            .execute(&mut *tx_a).await.unwrap();
        assert_eq!(delete_res.rows_affected(), 0, "Security Violation: User A deleted User B's project");
        tx_a.commit().await.unwrap();
    }

    // Test 3: Pooled connection cannot retain identity across checkouts
    #[tokio::test]
    async fn test_pooled_connection_does_not_leak_identity() {
        let pool = setup_test_db_pool().await;
        let user_a = Uuid::new_v4();

        // Checkout connection 1, set transaction identity, and commit
        {
            let mut tx_a = pool.begin().await.unwrap();
            sqlx::query("SET LOCAL ROLE authenticated").execute(&mut *tx_a).await.unwrap();
            sqlx::query("SELECT set_config('request.jwt.claim.sub', $1, true)")
                .bind(user_a.to_string())
                .execute(&mut *tx_a).await.unwrap();
            tx_a.commit().await.unwrap();
        }

        // Checkout next connection from pool without setting identity
        let mut conn = pool.acquire().await.unwrap();
        let current_sub: Option<String> = sqlx::query_scalar("SELECT current_setting('request.jwt.claim.sub', true)")
            .fetch_one(&mut *conn).await.unwrap();
        
        assert!(current_sub.is_none() || current_sub.unwrap().is_empty(), 
            "Critical Security Bug: Residual identity leaked across pooled connection checkout");
    }

    // Test 4: Role with BYPASSRLS is not used for backend connection
    #[tokio::test]
    async fn test_backend_connection_role_lacks_bypassrls() {
        let pool = setup_test_db_pool().await;
        let mut conn = pool.acquire().await.unwrap();
        
        let has_bypassrls: bool = sqlx::query_scalar(
            "SELECT rolbypassrls FROM pg_roles WHERE rolname = current_user"
        ).fetch_one(&mut *conn).await.unwrap();

        let is_superuser: bool = sqlx::query_scalar(
            "SELECT rolsuper FROM pg_roles WHERE rolname = current_user"
        ).fetch_one(&mut *conn).await.unwrap();

        assert!(!has_bypassrls, "Configuration Failure: Backend role has BYPASSRLS enabled");
        assert!(!is_superuser, "Configuration Failure: Backend role is a PostgreSQL superuser");
    }

    // Test 5: Missing or invalid transaction identity yields no access to user-owned records
    #[tokio::test]
    async fn test_missing_transaction_identity_yields_zero_records() {
        let pool = setup_test_db_pool().await;
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE authenticated").execute(&mut *tx).await.unwrap();
        // Explicitly omit setting request.jwt.claim.sub

        let rows = sqlx::query("SELECT * FROM project_profiles")
            .fetch_all(&mut *tx).await.unwrap();

        assert_eq!(rows.len(), 0, "Security Failure: Query without user identity returned user records");
        tx.commit().await.unwrap();
    }
}
```

---

## 7. Migration Structure & Verification Evidence (Prompt 03 & 03.1)

### 7.1 Implemented Migration Files

Versioned SQL migrations are organized strictly in [`apps/api/migrations/`](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/apps/api/migrations):

1. **`20261126000001_roles_and_extensions.sql`**: Configures `uuid-ossp`, `pgcrypto`, `auth` schema stub for vanilla PostgreSQL, `anon`, `authenticated`, and non-privileged `hackforge_backend` role. Defines `public.current_user_id()`.
2. **`20261126000002_core_schema.sql`**: Creates all 13 application tables with strict foreign keys, CHECK constraints, and UTC timestamps.
3. **`20261126000003_indexes_and_constraints.sql`**: B-tree and GIN indexes for query performance, lookups, and sorting.
4. **`20261126000004_row_level_security.sql`**: Enforces `FORCE ROW LEVEL SECURITY`, configures public catalog read policies with child table visibility bound to parent opportunity status, authenticated user isolation, and append-only audit event policies.
5. **`20261127000001_opportunity_intelligence.sql`**: Extends `opportunities` with categories (`hackathon`, `competition`, `fellowship`, `grant`, `developer_program`, `internship`, `other`), website and application URLs, publication timestamps, timezone, technology tags, and `cancelled` status. Enforces URL protocol constraints (`http://` and `https://` only) to block dangerous schemes (`javascript:`, `data:`, `file:`). Extends `opportunity_sources` with verification status and notes. Links `requirement_evidence` directly to opportunities. Implements administrative RLS policies for `hackforge_backend`.

> [!IMPORTANT]
> **SQLx Migration Discovery Hygiene:**  
> The rollback teardown script has been moved to [`apps/api/scripts/rollback_all.sql`](file:///C:/Users/Abhinav/.gemini/antigravity/scratch/HackForge-AI/apps/api/scripts/rollback_all.sql) so that SQLx's compile-time migration scanner (`sqlx::migrate!("./migrations")`) scans exclusively versioned forward migration files without failing on unversioned teardown scripts.

### 7.2 Execution Instructions

To execute migrations against a local or target PostgreSQL database:

```bash
# Using standard psql client
psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f apps/api/migrations/20261126000001_roles_and_extensions.sql
psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f apps/api/migrations/20261126000002_core_schema.sql
psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f apps/api/migrations/20261126000003_indexes_and_constraints.sql
psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f apps/api/migrations/20261126000004_row_level_security.sql

# Or using SQLx CLI
sqlx migrate run --source apps/api/migrations

# To run teardown / rollback (development and test environments only):
psql "$DATABASE_URL" -f apps/api/scripts/rollback_all.sql
```

### 7.3 Verified PostgreSQL 16 Test Results (Prompt 03.2 Final Security Audit)

Executed against live PostgreSQL 16 engine (`docker exec hackforge-role-verify psql -v ON_ERROR_STOP=1 -f /tmp/verify.sql`) connected directly as `hackforge_backend`:

- `TEST PASSED: Test 1.1: hackforge_backend is created with NOLOGIN (no usable default credential)`
- `TEST PASSED: Test 1.2: hackforge_backend lacks SUPERUSER privilege`
- `TEST PASSED: Test 1.3: hackforge_backend lacks BYPASSRLS privilege`
- `TEST PASSED: Test 1.4: hackforge_backend has membership in authenticated role`
- `TEST PASSED: Test 1.5: hackforge_backend has membership in anon role`
- `TEST PASSED: Test 2.1: Administrative ALTER ROLE successfully enabled LOGIN for hackforge_backend`
- `TEST PASSED: Test 3.1: Successfully connected as hackforge_backend`
- `TEST PASSED: Test 3.2: hackforge_backend denied CREATE TABLE in public schema (least-privilege)`
- `TEST PASSED: Test 4.1: hackforge_backend successfully executed SET LOCAL ROLE anon`
- `TEST PASSED: Test 4.2: Anonymous user CAN read published opportunity`
- `TEST PASSED: Test 4.3: Anonymous user CANNOT read draft opportunity`
- `TEST PASSED: Test 4.4: Anonymous user CANNOT read archived opportunity`
- `TEST PASSED: Test 4.5: Anonymous user CAN read sources of published opportunity`
- `TEST PASSED: Test 4.6: Anonymous user CANNOT read sources of draft opportunity`
- `TEST PASSED: Test 4.7: Anonymous user CANNOT read sources of archived opportunity`
- `TEST PASSED: Test 4.8: Anonymous user CAN read rules of published opportunity`
- `TEST PASSED: Test 4.9: Anonymous user CANNOT read rules of draft opportunity`
- `TEST PASSED: Test 4.10: Anonymous user CANNOT read rules of archived opportunity`
- `TEST PASSED: Test 4.11: Anonymous user CAN read evidence of published opportunity`
- `TEST PASSED: Test 4.12: Anonymous user CANNOT read evidence of draft opportunity`
- `TEST PASSED: Test 4.13: Anonymous user CANNOT read evidence of archived opportunity`
- `TEST PASSED: Test 4.14: Anonymous user denied SELECT on project_profiles (insufficient_privilege)`
- `TEST PASSED: Test 4.15: Anonymous user denied SELECT on user_profiles (insufficient_privilege)`
- `TEST PASSED: Test 4.16: Current user reverts to hackforge_backend after COMMIT`
- `TEST PASSED: Test 5.1: hackforge_backend successfully executed SET LOCAL ROLE authenticated`
- `TEST PASSED: Test 5.2: User A cannot read User B project (RLS filtered to 0 rows)`
- `TEST PASSED: Test 5.3: User A cannot update User B project (0 rows affected)`
- `TEST PASSED: Test 5.4: User A cannot delete User B project (0 rows affected)`
- `TEST PASSED: Test 6: Missing identity context yields 0 rows for private records`
- `TEST PASSED: Test 7.1: Transaction-local request.jwt.claim.sub discarded after commit`
- `TEST PASSED: Test 7.2: Role reverted to hackforge_backend (no authenticated role retention)`
- `TEST PASSED: Test 7.3: Transaction-local request.jwt.claim.sub discarded after rollback`
- `TEST PASSED: Test 7.4: Role reverted to hackforge_backend after rollback`
- `TEST PASSED: Test 8: Cross-user strategy plan insertion blocked by RLS WITH CHECK policy`
- `TEST PASSED: Test 9.1: Check constraint rejected invalid opportunity status`
- `TEST PASSED: Test 9.2: chk_opportunity_dates rejected deadline > event_end`
- `TEST PASSED: Test 9.3: chk_match_overall_score rejected overall_score > 100.0`
- `TEST PASSED: Test 10: Rollback script successfully dropped all 13 application tables`

### 7.4 Verified PostgreSQL 16 Test Results (Prompt 05 Opportunity Intelligence & Evidence Suite)

Executed against live PostgreSQL 16 engine (`docker exec hackforge-opp-test psql -U hackforge_backend -d hackforge -f /opportunity_security_verify.sql`):

- `TEST PASSED: Anon user can read active opportunity`
- `TEST PASSED: Anon user cannot read draft opportunity (RLS active)`
- `TEST PASSED: Anon user can read sources of public opportunity`
- `TEST PASSED: Anon user cannot read sources of draft opportunity`
- `TEST PASSED: Anon user cannot read evidence of draft opportunity`
- `TEST PASSED: Authenticated user cannot INSERT into opportunities (Permission Denied)`
- `TEST PASSED: Authenticated user cannot UPDATE opportunities (Permission Denied)`
- `TEST PASSED: Anon user cannot INSERT into opportunities (Permission Denied)`
- `TEST PASSED: User A successfully saved and read opportunity`
- `TEST PASSED: User B cannot read User A saved opportunity (0 rows returned)`
- `TEST PASSED: User B cannot update User A saved opportunity (0 rows affected)`
- `TEST PASSED: User B cannot delete User A saved opportunity (0 rows affected)`
- `TEST PASSED: User A successfully cleaned up saved bookmark`
- `TEST PASSED: javascript: URL rejected by check constraint`
- `TEST PASSED: data: URL rejected by check constraint`
- `TEST PASSED: file: URL rejected by check constraint in sources`
- `TEST PASSED: Invalid category rejected by check constraint`
- `TEST PASSED: Invalid status rejected by check constraint`
- `=== ALL OPPORTUNITY SECURITY & RLS VERIFICATION TESTS PASSED (17/17) ===`

### 7.5 Verified PostgreSQL 16 Test Results (Prompt 07 & 07.1 Matching Engine Hardening Suite)

Executed against live PostgreSQL 16 engine (`docker exec pg_audit_071 psql -U postgres -d postgres -f apps/api/tests/matching_security_verify.sql`):

- `ASSERTION 1 PASSED: Invalid coverage_percentage (> 100) rejected by check constraint`
- `ASSERTION 2 PASSED: Invalid confidence_level rejected by check constraint`
- `ASSERTION 3 PASSED: Invalid eligibility_status rejected by check constraint`
- `ASSERTION 4 PASSED: is_actionable defaults to FALSE on unexplicit insert (Migration 20261128000003)`
- `ASSERTION 5 PASSED: Unique constraint and upsert behavior validated`
- `ASSERTION 6 PASSED: User A can read own match score`
- `ASSERTION 7 PASSED: User B cannot read User A match score (RLS returns 0 rows)`
- `ASSERTION 8 PASSED: User B cannot update User A match score (0 rows affected)`
- `ASSERTION 9 PASSED: User B cannot delete User A match score`
- `ASSERTION 10 PASSED: User B cannot insert match score under User A user_id`
- `ASSERTION 11 PASSED: Anon user cannot read match_scores (table permission denied)`
- `ASSERTION 12 PASSED: Anon user cannot insert match scores`
- `ASSERTION 13 PASSED: Backend user under identity context can read own match score`
- `ASSERTION 14 PASSED: Backend admin context can read all match scores`
- `=== ALL 14 MATCHING SECURITY & RLS ASSERTIONS PASSED ===`

### 7.6 Verified PostgreSQL 16 Test Results (Prompt 08 Strategy Intelligence Suite)

Executed against live PostgreSQL 16 engine (`docker exec pg_audit_08 psql -U postgres -d postgres -f apps/api/tests/strategy_security_verify.sql`):

- `ASSERTION 1 PASSED: Invalid generation_mode rejected by check constraint`
- `ASSERTION 2 PASSED: Invalid concept_count (> 3) rejected by check constraint`
- `ASSERTION 3 PASSED: Invalid eligibility_context rejected by check constraint`
- `ASSERTION 4 PASSED: is_actionable defaults to FALSE on unexplicit insert (Migration 20261129000001)`
- `ASSERTION 5 PASSED: Unique constraint and upsert behavior validated`
- `ASSERTION 6 PASSED: User A can read own strategy run`
- `ASSERTION 7 PASSED: User B cannot read User A strategy run (RLS returns 0 rows)`
- `ASSERTION 8 PASSED: User B cannot update User A strategy run (0 rows affected)`
- `ASSERTION 9 PASSED: User B cannot delete User A strategy run (0 rows affected)`
- `ASSERTION 10 PASSED: User B cannot insert strategy run under User A user_id`
- `ASSERTION 11 PASSED: Anon user cannot read strategy_runs (table permission denied)`
- `ASSERTION 12 PASSED: Anon user cannot insert into strategy_runs`
- `ASSERTION 13 PASSED: Backend user under identity context can read own strategy run`
- `ASSERTION 14 PASSED: Backend admin context can read all strategy runs`
- `=== ALL 14 STRATEGY SECURITY & RLS ASSERTIONS PASSED ===`

### 7.7 Execution Workspace Schema & RLS Architecture (Prompt 10)

Added via forward-only migration `apps/api/migrations/20261129000002_execution_workspace_schema.sql`:

#### 1. Schema Tables
- **`public.execution_plans`**:
  - `id UUID PRIMARY KEY DEFAULT gen_random_uuid()`
  - `user_id UUID NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE`
  - `opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE CASCADE`
  - `strategy_run_id UUID REFERENCES public.strategy_runs(id) ON DELETE SET NULL`
  - `selected_concept_id TEXT`
  - `title TEXT NOT NULL CHECK (char_length(trim(title)) >= 1 AND char_length(title) <= 200)`
  - `description TEXT`
  - `status TEXT NOT NULL DEFAULT 'NOT_STARTED' CHECK (status IN ('NOT_STARTED', 'IN_PROGRESS', 'BLOCKED', 'COMPLETED', 'ARCHIVED'))`
  - `start_date DATE`
  - `target_completion_date DATE`
  - `created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`
  - `updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`
  - `CONSTRAINT uq_execution_plans_user_opp UNIQUE (user_id, opportunity_id)`

- **`public.execution_milestones`**:
  - `id UUID PRIMARY KEY DEFAULT gen_random_uuid()`
  - `execution_plan_id UUID NOT NULL REFERENCES public.execution_plans(id) ON DELETE CASCADE`
  - `title TEXT NOT NULL CHECK (char_length(trim(title)) >= 1 AND char_length(title) <= 200)`
  - `description TEXT`
  - `sequence_order INT NOT NULL DEFAULT 1 CHECK (sequence_order >= 0)`
  - `status TEXT NOT NULL DEFAULT 'NOT_STARTED' CHECK (status IN ('NOT_STARTED', 'IN_PROGRESS', 'BLOCKED', 'COMPLETED'))`
  - `target_date DATE`
  - `completed_at TIMESTAMPTZ`
  - `created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`
  - `updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`

- **`public.execution_tasks`**:
  - `id UUID PRIMARY KEY DEFAULT gen_random_uuid()`
  - `execution_plan_id UUID NOT NULL REFERENCES public.execution_plans(id) ON DELETE CASCADE`
  - `milestone_id UUID REFERENCES public.execution_milestones(id) ON DELETE SET NULL`
  - `title TEXT NOT NULL CHECK (char_length(trim(title)) >= 1 AND char_length(title) <= 250)`
  - `description TEXT`
  - `sequence_order INT NOT NULL DEFAULT 1 CHECK (sequence_order >= 0)`
  - `status TEXT NOT NULL DEFAULT 'TODO' CHECK (status IN ('TODO', 'IN_PROGRESS', 'BLOCKED', 'COMPLETED'))`
  - `priority TEXT NOT NULL DEFAULT 'MEDIUM' CHECK (priority IN ('LOW', 'MEDIUM', 'HIGH'))`
  - `target_date DATE`
  - `notes TEXT`
  - `reference_url TEXT CHECK (reference_url IS NULL OR reference_url ~* '^https?://')`
  - `completed_at TIMESTAMPTZ`
  - `created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`
  - `updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`

#### 2. RLS Multi-Tenant Policies
- **`execution_plans`**: Enforces `user_id = public.current_user_id()` with backend identity scoping and `public.is_admin_transaction()` bypass.
- **`execution_milestones`**: Scoped via parent plan ownership: `EXISTS (SELECT 1 FROM public.execution_plans p WHERE p.id = execution_milestones.execution_plan_id AND p.user_id = public.current_user_id())`.
- **`execution_tasks`**: Scoped via parent plan ownership: `EXISTS (SELECT 1 FROM public.execution_plans p WHERE p.id = execution_tasks.execution_plan_id AND p.user_id = public.current_user_id())`.
- Tested in `apps/api/tests/execution_security_verify.sql` with 17 assertions covering check constraints, cascades, cross-tenant isolation, and composite referential integrity.

### 7.8 Execution Workspace Referential Integrity Hardening (Prompt 11 Release Audit)

Added via forward-only migration `apps/api/migrations/20261129000003_execution_workspace_integrity.sql`:

#### 1. Cross-Plan Milestone Association Prevention
- Previously, `execution_tasks` had a simple single-column foreign key `milestone_id REFERENCES execution_milestones(id)`. This permitted a task belonging to `Plan A` to reference a milestone belonging to `Plan B`.
- **Hardenings Applied:**
  - Added unique composite constraint `uq_execution_milestones_id_plan UNIQUE (id, execution_plan_id)` on `public.execution_milestones`.
  - Replaced simple FK on `execution_tasks` with composite foreign key:
    ```sql
    ALTER TABLE public.execution_tasks
        ADD CONSTRAINT fk_execution_tasks_milestone_plan
        FOREIGN KEY (milestone_id, execution_plan_id)
        REFERENCES public.execution_milestones (id, execution_plan_id)
        ON DELETE SET NULL;
    ```
  - Standard PostgreSQL semantics: when `milestone_id IS NULL`, the task is unassigned. When `milestone_id` is non-null, both `milestone_id` and `execution_plan_id` must match the parent milestone, guaranteeing at the database level that tasks cannot belong to milestones of a different plan.

#### 2. Cross-Tenant / Cross-Opportunity Strategy Run Association Prevention
- Previously, `execution_plans` had a single-column foreign key `strategy_run_id REFERENCES strategy_runs(id)`.
- **Hardenings Applied:**
  - Added unique composite constraint `uq_strategy_runs_id_user_opp UNIQUE (id, user_id, opportunity_id)` on `public.strategy_runs`.
  - Replaced simple FK on `execution_plans` with composite foreign key:
    ```sql
    ALTER TABLE public.execution_plans
        ADD CONSTRAINT fk_execution_plans_strategy_user_opp
        FOREIGN KEY (strategy_run_id, user_id, opportunity_id)
        REFERENCES public.strategy_runs (id, user_id, opportunity_id)
        ON DELETE SET NULL;
    ```
  - Strictly prevents linking an execution plan to a strategy run belonging to another user or another opportunity.
- Tested in `apps/api/tests/execution_security_verify.sql` with 20 executed assertions covering check constraints, cascades, column-list `SET NULL` deletion semantics, RLS cross-tenant isolation, pooled identity cleanup, and composite referential integrity.

### 7.9 Execution Workspace Column-List Deletion Semantics (Prompt 11.1 Correction)

Added via forward-only corrective migration `apps/api/migrations/20261201000001_execution_fk_deletion_semantics.sql`:

- **Problem Corrected:** In migration `20261129000003`, `ON DELETE SET NULL` without a column list attempted to set *all* referencing columns in the composite foreign key to `NULL`, which would fail against `NOT NULL` parent/ownership columns (`execution_plan_id`, `user_id`, `opportunity_id`).
- **PostgreSQL 16 Column-List `ON DELETE SET NULL` Semantics:**
  - `fk_execution_tasks_milestone_plan`:
    ```sql
    FOREIGN KEY (milestone_id, execution_plan_id)
    REFERENCES public.execution_milestones(id, execution_plan_id)
    ON DELETE SET NULL (milestone_id)
    ```
    Deleting a milestone nulls **only** `execution_tasks.milestone_id`, preserving the task and its `execution_plan_id`.
  - `fk_execution_plans_strategy_user_opp`:
    ```sql
    FOREIGN KEY (strategy_run_id, user_id, opportunity_id)
    REFERENCES public.strategy_runs(id, user_id, opportunity_id)
    ON DELETE SET NULL (strategy_run_id)
    ```
    Deleting a strategy run nulls **only** `execution_plans.strategy_run_id`, preserving the execution plan, `user_id`, `opportunity_id`, milestones, and tasks.
- **Executed Verification:** Verified against Docker `postgres:16-alpine` (`PostgreSQL 16.15`) in `apps/api/tests/execution_security_verify.sql` (20/20 assertions passed, exit code 0).





