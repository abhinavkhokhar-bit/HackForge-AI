-- ==============================================================================
-- Migration 0002: Core Schema & Entity Definitions
-- ==============================================================================
-- Implements all 13 core domain tables according to docs/DATABASE_DESIGN.md.
-- Enforces referential integrity, UUID primary keys, and UTC timestamps.
-- ==============================================================================

-- 1. user_profiles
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

-- 2. opportunities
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
    total_prize_pool_usd NUMERIC(12, 2) NOT NULL DEFAULT 0.00 CHECK (total_prize_pool_usd >= 0.00),
    registration_start_at TIMESTAMPTZ NOT NULL,
    submission_deadline_at TIMESTAMPTZ NOT NULL,
    event_start_at TIMESTAMPTZ NOT NULL,
    event_end_at TIMESTAMPTZ NOT NULL,
    is_featured BOOLEAN NOT NULL DEFAULT FALSE,
    status TEXT NOT NULL CHECK (status IN ('draft', 'published', 'active', 'submission_closed', 'archived')),
    verified_at TIMESTAMPTZ,
    verified_by TEXT,
    confidence_score NUMERIC(3, 2) NOT NULL DEFAULT 1.00 CHECK (confidence_score >= 0.0 AND confidence_score <= 1.0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_opportunity_dates CHECK (submission_deadline_at <= event_end_at)
);

-- 3. opportunity_sources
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

-- 4. eligibility_rules
CREATE TABLE public.eligibility_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE CASCADE,
    rule_category TEXT NOT NULL CHECK (rule_category IN (
        'country_restriction', 'age_limit', 'student_status', 
        'team_size', 'format_attendance', 'hardware_software', 
        'prior_code_ip', 'custom'
    )),
    rule_operator TEXT NOT NULL CHECK (rule_operator IN (
        'equals', 'not_equals', 'in_set', 'not_in_set', 
        'gte', 'lte', 'between', 'boolean_flag'
    )),
    expected_value JSONB NOT NULL,
    is_mandatory BOOLEAN NOT NULL DEFAULT TRUE,
    description TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 5. requirement_evidence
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

-- 6. eligibility_assessments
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

-- 7. match_scores
CREATE TABLE public.match_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE CASCADE,
    overall_score NUMERIC(5, 2) NOT NULL CHECK (overall_score >= 0.0 AND overall_score <= 100.0),
    skills_score NUMERIC(5, 2) NOT NULL CHECK (skills_score >= 0.0 AND skills_score <= 100.0),
    eligibility_score NUMERIC(5, 2) NOT NULL CHECK (eligibility_score >= 0.0 AND eligibility_score <= 100.0),
    time_commitment_score NUMERIC(5, 2) NOT NULL CHECK (time_commitment_score >= 0.0 AND time_commitment_score <= 100.0),
    portfolio_score NUMERIC(5, 2) NOT NULL CHECK (portfolio_score >= 0.0 AND portfolio_score <= 100.0),
    contributing_factors JSONB NOT NULL,
    calculated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_user_opportunity_match UNIQUE(user_id, opportunity_id)
);

-- 8. saved_opportunities
CREATE TABLE public.saved_opportunities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE CASCADE,
    notes TEXT,
    priority TEXT NOT NULL DEFAULT 'medium' CHECK (priority IN ('low', 'medium', 'high', 'critical')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_saved_user_opp UNIQUE(user_id, opportunity_id)
);

-- 9. project_profiles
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

-- 10. strategy_plans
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

-- 11. milestones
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

-- 12. submission_checklists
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

-- 13. audit_events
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
