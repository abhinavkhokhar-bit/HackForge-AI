-- ==============================================================================
-- Migration: 20261129000001_strategy_intelligence_schema.sql
-- Description: Creates public.strategy_runs for persisting evidence-grounded
--              project strategy assessments, with strict RLS multi-tenant isolation.
-- ==============================================================================

-- 1. Create strategy_runs table
CREATE TABLE IF NOT EXISTS public.strategy_runs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE CASCADE,
    generation_mode TEXT NOT NULL CHECK (generation_mode IN ('DETERMINISTIC', 'AI_ASSISTED', 'AI_FALLBACK')),
    algorithm_version TEXT NOT NULL DEFAULT '1.0.0',
    selected_concept_id TEXT,
    concept_count INT NOT NULL DEFAULT 1 CHECK (concept_count >= 1 AND concept_count <= 3),
    eligibility_context TEXT NOT NULL DEFAULT 'NOT_ASSESSED'
        CHECK (eligibility_context IN ('ELIGIBLE', 'INELIGIBLE', 'NEEDS_VERIFICATION', 'NOT_ASSESSED')),
    is_actionable BOOLEAN NOT NULL DEFAULT FALSE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_strategy_runs_user_opp UNIQUE (user_id, opportunity_id)
);

COMMENT ON TABLE public.strategy_runs IS 
    'Stores evidence-grounded project strategy intelligence assessments linking opportunity requirements, user capabilities, and actionable implementation roadmaps.';

COMMENT ON COLUMN public.strategy_runs.is_actionable IS 
    'Indicates if strategy is actionable for real participation. Defaults to FALSE. Must be FALSE if user is INELIGIBLE, NEEDS_VERIFICATION, or NOT_ASSESSED.';

-- 2. Performance Indexes
CREATE INDEX IF NOT EXISTS idx_strategy_runs_user_opp
    ON public.strategy_runs(user_id, opportunity_id);

CREATE INDEX IF NOT EXISTS idx_strategy_runs_created_at
    ON public.strategy_runs(created_at DESC);

-- 3. Row-Level Security
ALTER TABLE public.strategy_runs ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.strategy_runs FORCE ROW LEVEL SECURITY;

-- Permissions grants
GRANT SELECT, INSERT, UPDATE, DELETE ON public.strategy_runs TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.strategy_runs TO hackforge_backend;
-- Anon user is NOT granted any table access on strategy_runs

-- Authenticated User Policy (Direct JWT access if used)
DROP POLICY IF EXISTS "Users manage own strategy runs" ON public.strategy_runs;
CREATE POLICY "Users manage own strategy runs" ON public.strategy_runs
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

-- Backend Service User Policy (Pool operating with user transaction identity)
DROP POLICY IF EXISTS "Backend user manages own strategy runs" ON public.strategy_runs;
CREATE POLICY "Backend user manages own strategy runs" ON public.strategy_runs
    FOR ALL TO hackforge_backend
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

-- Backend Service Admin Policy (Admin transaction context)
DROP POLICY IF EXISTS "Admin manages all strategy runs" ON public.strategy_runs;
CREATE POLICY "Admin manages all strategy runs" ON public.strategy_runs
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());
