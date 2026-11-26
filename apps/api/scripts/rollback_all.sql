-- ==============================================================================
-- Rollback / Teardown Script: Reverses Migrations 0001 through 0004
-- ==============================================================================
-- Location: apps/api/scripts/rollback_all.sql
-- CAUTION: Drops all application tables, schemas, policies, and helper functions.
-- Intended for local test teardown and clean-slate resets.
-- ==============================================================================

-- Drop tables in reverse dependency order
DROP TABLE IF EXISTS public.audit_events CASCADE;
DROP TABLE IF EXISTS public.submission_checklists CASCADE;
DROP TABLE IF EXISTS public.milestones CASCADE;
DROP TABLE IF EXISTS public.strategy_plans CASCADE;
DROP TABLE IF EXISTS public.project_profiles CASCADE;
DROP TABLE IF EXISTS public.saved_opportunities CASCADE;
DROP TABLE IF EXISTS public.match_scores CASCADE;
DROP TABLE IF EXISTS public.eligibility_assessments CASCADE;
DROP TABLE IF EXISTS public.requirement_evidence CASCADE;
DROP TABLE IF EXISTS public.eligibility_rules CASCADE;
DROP TABLE IF EXISTS public.opportunity_sources CASCADE;
DROP TABLE IF EXISTS public.opportunities CASCADE;
DROP TABLE IF EXISTS public.user_profiles CASCADE;

-- Drop helper function
DROP FUNCTION IF EXISTS public.current_user_id() CASCADE;

-- Note: The auth schema and roles (anon, authenticated, hackforge_backend)
-- are not dropped automatically as they may be shared by Supabase infrastructure.
