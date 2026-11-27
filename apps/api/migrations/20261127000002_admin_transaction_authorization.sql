-- ==============================================================================
-- Migration 0006: Database-Enforced Administrative Transaction Authorization
-- ==============================================================================
-- Replaces unconditional 'hackforge_backend' DML policies on catalog tables with
-- policies requiring explicit, verified administrative transaction context.
--
-- Security Invariants:
-- 1. Introduces public.is_admin_transaction() helper checking:
--    - request.jwt.claim.sub IS NOT NULL AND != ''
--    - request.jwt.claim.role IN ('admin', 'curator')
-- 2. DML on opportunities, opportunity_sources, eligibility_rules, and
--    requirement_evidence requires is_admin_transaction() == true.
-- 3. Ordinary hackforge_backend transactions without admin marker cannot write.
-- 4. Ordinary backend transactions can only SELECT published catalog records.
-- 5. Existing anonymous/authenticated SELECT policies remain strictly intact.
-- ==============================================================================

-- 1. Helper function for verifying administrative transaction context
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

GRANT EXECUTE ON FUNCTION public.is_admin_transaction() TO anon, authenticated, hackforge_backend;

-- 2. Opportunities table policy hardening
DROP POLICY IF EXISTS "Backend service manages opportunities" ON public.opportunities;

CREATE POLICY admin_manage_opportunities ON public.opportunities
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

CREATE POLICY backend_read_published_opportunities ON public.opportunities
    FOR SELECT TO hackforge_backend
    USING (status IN ('published', 'active', 'submission_closed'));

-- 3. Opportunity sources table policy hardening
DROP POLICY IF EXISTS "Backend service manages sources" ON public.opportunity_sources;

CREATE POLICY admin_manage_sources ON public.opportunity_sources
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

CREATE POLICY backend_read_published_sources ON public.opportunity_sources
    FOR SELECT TO hackforge_backend
    USING (EXISTS (
        SELECT 1 FROM public.opportunities o 
        WHERE o.id = opportunity_sources.opportunity_id 
          AND o.status IN ('published', 'active', 'submission_closed')
    ));

-- 4. Eligibility rules table policy hardening
DROP POLICY IF EXISTS "Backend service manages rules" ON public.eligibility_rules;

CREATE POLICY admin_manage_rules ON public.eligibility_rules
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

CREATE POLICY backend_read_published_rules ON public.eligibility_rules
    FOR SELECT TO hackforge_backend
    USING (EXISTS (
        SELECT 1 FROM public.opportunities o 
        WHERE o.id = eligibility_rules.opportunity_id 
          AND o.status IN ('published', 'active', 'submission_closed')
    ));

-- 5. Requirement evidence table policy hardening
DROP POLICY IF EXISTS "Backend service manages evidence" ON public.requirement_evidence;

CREATE POLICY admin_manage_evidence ON public.requirement_evidence
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

CREATE POLICY backend_read_published_evidence ON public.requirement_evidence
    FOR SELECT TO hackforge_backend
    USING (
        (opportunity_id IS NOT NULL AND EXISTS (
            SELECT 1 FROM public.opportunities o 
            WHERE o.id = requirement_evidence.opportunity_id 
              AND o.status IN ('published', 'active', 'submission_closed')
        ))
        OR (eligibility_rule_id IS NOT NULL AND EXISTS (
            SELECT 1 FROM public.eligibility_rules r
            JOIN public.opportunities o ON o.id = r.opportunity_id
            WHERE r.id = requirement_evidence.eligibility_rule_id
              AND o.status IN ('published', 'active', 'submission_closed')
        ))
    );
