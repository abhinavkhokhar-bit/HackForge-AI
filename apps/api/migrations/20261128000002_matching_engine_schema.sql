-- ------------------------------------------------------------------------------
-- Migration: 20261128000002_matching_engine_schema.sql
-- Description: Extends match_scores schema with explainability, coverage,
--              confidence, algorithm versioning, and backend RLS policies.
-- ------------------------------------------------------------------------------

-- 1. Extend match_scores with coverage, confidence, and eligibility context
ALTER TABLE public.match_scores
    ADD COLUMN IF NOT EXISTS coverage_percentage NUMERIC(5, 2) NOT NULL DEFAULT 100.00
        CHECK (coverage_percentage >= 0.0 AND coverage_percentage <= 100.0),
    ADD COLUMN IF NOT EXISTS confidence_level TEXT NOT NULL DEFAULT 'HIGH'
        CHECK (confidence_level IN ('HIGH', 'MEDIUM', 'LOW')),
    ADD COLUMN IF NOT EXISTS algorithm_version TEXT NOT NULL DEFAULT '1.0.0',
    ADD COLUMN IF NOT EXISTS eligibility_status TEXT NOT NULL DEFAULT 'NOT_ASSESSED'
        CHECK (eligibility_status IN ('ELIGIBLE', 'INELIGIBLE', 'NEEDS_VERIFICATION', 'NOT_ASSESSED')),
    ADD COLUMN IF NOT EXISTS is_actionable BOOLEAN NOT NULL DEFAULT TRUE,
    ADD COLUMN IF NOT EXISTS action_recommendation TEXT NOT NULL DEFAULT '';

-- 2. Row-Level Security Policies for Backend Service
-- Drop existing policies if they exist to ensure idempotence
DROP POLICY IF EXISTS "Backend user manages own match scores" ON public.match_scores;
DROP POLICY IF EXISTS "Admin manages all match scores" ON public.match_scores;

-- Backend pool operating under user transaction identity can manage user's own match scores
CREATE POLICY "Backend user manages own match scores" ON public.match_scores
    FOR ALL TO hackforge_backend
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

-- Administrative transaction context can inspect or manage all match scores
CREATE POLICY "Admin manages all match scores" ON public.match_scores
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

-- 3. Performance Indexes
CREATE INDEX IF NOT EXISTS idx_match_scores_user_time
    ON public.match_scores(user_id, calculated_at DESC);
