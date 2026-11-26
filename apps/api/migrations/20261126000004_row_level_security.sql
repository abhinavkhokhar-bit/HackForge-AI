-- ==============================================================================
-- Migration 0004: Row-Level Security Policies and Table Grants
-- ==============================================================================
-- Enables FORCE ROW LEVEL SECURITY across all application tables.
-- Defines tenant-isolation and public read policies.
-- Assigns least-privilege grants to anon, authenticated, and hackforge_backend.
-- ==============================================================================

-- 1. Enable and Force RLS on all public tables
ALTER TABLE public.user_profiles ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.user_profiles FORCE ROW LEVEL SECURITY;

ALTER TABLE public.opportunities ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.opportunities FORCE ROW LEVEL SECURITY;

ALTER TABLE public.opportunity_sources ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.opportunity_sources FORCE ROW LEVEL SECURITY;

ALTER TABLE public.eligibility_rules ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.eligibility_rules FORCE ROW LEVEL SECURITY;

ALTER TABLE public.requirement_evidence ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.requirement_evidence FORCE ROW LEVEL SECURITY;

ALTER TABLE public.eligibility_assessments ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.eligibility_assessments FORCE ROW LEVEL SECURITY;

ALTER TABLE public.match_scores ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.match_scores FORCE ROW LEVEL SECURITY;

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

-- 2. Minimum Table Grants
GRANT USAGE ON SCHEMA public TO hackforge_backend, authenticated, anon;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO authenticated, hackforge_backend;

-- Public read permissions
GRANT SELECT ON public.opportunities, public.opportunity_sources, public.eligibility_rules, public.requirement_evidence TO anon, authenticated;

-- Authenticated permissions on user-scoped tables
GRANT SELECT, INSERT, UPDATE, DELETE ON public.user_profiles TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.eligibility_assessments TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.match_scores TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.saved_opportunities TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.project_profiles TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.strategy_plans TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.milestones TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.submission_checklists TO authenticated;
GRANT SELECT, INSERT ON public.audit_events TO authenticated; -- Append-only

-- Backend service grants (runs under hackforge_backend and assumes authenticated role in transactions)
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO hackforge_backend;

-- Revoke default public schema create/table access
REVOKE ALL ON ALL TABLES IN SCHEMA public FROM PUBLIC;
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
REVOKE CREATE ON SCHEMA public FROM hackforge_backend;

-- ------------------------------------------------------------------------------
-- 3. Row-Level Security Policies
-- ------------------------------------------------------------------------------

-- Public catalog access: Child records are viewable ONLY if the parent opportunity has an approved public status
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

-- User Profiles
CREATE POLICY "Users access own profile" ON public.user_profiles
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

-- Eligibility Assessments & Match Scores
CREATE POLICY "Users access own assessments" ON public.eligibility_assessments
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

CREATE POLICY "Users access own match scores" ON public.match_scores
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

-- Saved Opportunities
CREATE POLICY "Users manage saved opportunities" ON public.saved_opportunities
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

-- Project Profiles
CREATE POLICY "Users manage own projects" ON public.project_profiles
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

-- Project Child Tables (Scoped via Project Profile Ownership)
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

-- Audit Events: Append-only immutability (No UPDATE or DELETE policies exist)
CREATE POLICY "Users view own audit records" ON public.audit_events
    FOR SELECT TO authenticated
    USING (actor_id = public.current_user_id());

CREATE POLICY "Users insert own audit records" ON public.audit_events
    FOR INSERT TO authenticated
    WITH CHECK (actor_id = public.current_user_id());
