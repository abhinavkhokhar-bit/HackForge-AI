-- ==============================================================================
-- Migration 0005: Opportunity Intelligence & Controlled Catalog Extensions
-- ==============================================================================
-- Extends the opportunities schema with categories, website/application URLs,
-- technology tags, timezones, publication timestamps, and controlled statuses.
-- Enforces URL protocol validation (HTTP/HTTPS only) and atomic date constraints.
-- ==============================================================================

-- 1. Extend opportunities table
ALTER TABLE public.opportunities 
    ADD COLUMN IF NOT EXISTS category TEXT NOT NULL DEFAULT 'hackathon',
    ADD COLUMN IF NOT EXISTS website_url TEXT,
    ADD COLUMN IF NOT EXISTS application_url TEXT,
    ADD COLUMN IF NOT EXISTS published_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS timezone TEXT NOT NULL DEFAULT 'UTC',
    ADD COLUMN IF NOT EXISTS technologies TEXT[] NOT NULL DEFAULT '{}';

-- 2. Update category constraint
ALTER TABLE public.opportunities 
    DROP CONSTRAINT IF EXISTS chk_opportunity_category;

ALTER TABLE public.opportunities 
    ADD CONSTRAINT chk_opportunity_category 
    CHECK (category IN ('hackathon', 'competition', 'fellowship', 'grant', 'developer_program', 'internship', 'other'));

-- 3. Update status constraint to include 'cancelled'
ALTER TABLE public.opportunities 
    DROP CONSTRAINT IF EXISTS opportunities_status_check;

ALTER TABLE public.opportunities 
    ADD CONSTRAINT opportunities_status_check 
    CHECK (status IN ('draft', 'published', 'active', 'submission_closed', 'archived', 'cancelled'));

-- 4. Protocol validation constraints (HTTP/HTTPS only, no javascript: or data:)
ALTER TABLE public.opportunities 
    DROP CONSTRAINT IF EXISTS chk_opportunity_website_url_protocol,
    DROP CONSTRAINT IF EXISTS chk_opportunity_application_url_protocol;

ALTER TABLE public.opportunities 
    ADD CONSTRAINT chk_opportunity_website_url_protocol 
    CHECK (website_url IS NULL OR website_url ~* '^https?://[^\s/$.?#].[^\s]*$'),
    ADD CONSTRAINT chk_opportunity_application_url_protocol 
    CHECK (application_url IS NULL OR application_url ~* '^https?://[^\s/$.?#].[^\s]*$');

-- 5. Extend opportunity_sources table
ALTER TABLE public.opportunity_sources 
    ADD COLUMN IF NOT EXISTS published_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS verification_status TEXT NOT NULL DEFAULT 'verified',
    ADD COLUMN IF NOT EXISTS notes TEXT;

ALTER TABLE public.opportunity_sources 
    DROP CONSTRAINT IF EXISTS chk_opportunity_sources_verification_status;

ALTER TABLE public.opportunity_sources 
    ADD CONSTRAINT chk_opportunity_sources_verification_status 
    CHECK (verification_status IN ('verified', 'unconfirmed', 'outdated', 'rejected'));

ALTER TABLE public.opportunity_sources 
    DROP CONSTRAINT IF EXISTS opportunity_sources_source_type_check;

ALTER TABLE public.opportunity_sources 
    ADD CONSTRAINT opportunity_sources_source_type_check 
    CHECK (source_type IN ('official_rules', 'portal_page', 'tos', 'sponsor_guide', 'announcement', 'official_announcement', 'other'));

ALTER TABLE public.opportunity_sources 
    DROP CONSTRAINT IF EXISTS chk_opportunity_sources_url_protocol;

ALTER TABLE public.opportunity_sources 
    ADD CONSTRAINT chk_opportunity_sources_url_protocol 
    CHECK (canonical_url ~* '^https?://[^\s/$.?#].[^\s]*$');

-- 6. Extend requirement_evidence table with direct opportunity linkage
ALTER TABLE public.requirement_evidence 
    ADD COLUMN IF NOT EXISTS opportunity_id UUID REFERENCES public.opportunities(id) ON DELETE CASCADE;

-- Backfill opportunity_id from eligibility_rules if existing
UPDATE public.requirement_evidence e
SET opportunity_id = r.opportunity_id
FROM public.eligibility_rules r
WHERE e.eligibility_rule_id = r.id AND e.opportunity_id IS NULL;

-- 7. Performance Indexes
CREATE INDEX IF NOT EXISTS idx_opportunities_category ON public.opportunities(category);
CREATE INDEX IF NOT EXISTS idx_opportunities_technologies ON public.opportunities USING GIN(technologies);
CREATE INDEX IF NOT EXISTS idx_opportunities_published_at ON public.opportunities(status, published_at DESC);
CREATE INDEX IF NOT EXISTS idx_opportunities_submission_deadline ON public.opportunities(submission_deadline_at ASC);
CREATE INDEX IF NOT EXISTS idx_requirement_evidence_opp ON public.requirement_evidence(opportunity_id);

-- 8. Update RLS Policy for requirement_evidence to support direct opportunity linkage
DROP POLICY IF EXISTS "Public evidence viewable for public opportunities" ON public.requirement_evidence;

CREATE POLICY "Public evidence viewable for public opportunities" ON public.requirement_evidence
    FOR SELECT TO anon, authenticated
    USING (
        (opportunity_id IS NOT NULL AND EXISTS (
            SELECT 1 FROM public.opportunities o
            WHERE o.id = opportunity_id
              AND o.status IN ('published', 'active', 'submission_closed')
        ))
        OR (eligibility_rule_id IS NOT NULL AND EXISTS (
            SELECT 1 FROM public.eligibility_rules r
            JOIN public.opportunities o ON o.id = r.opportunity_id
            WHERE r.id = eligibility_rule_id
              AND o.status IN ('published', 'active', 'submission_closed')
        ))
    );

-- 9. Backend Service Administrative RLS Policies
-- Enables hackforge_backend (which has NOBYPASSRLS under FORCE RLS) to create,
-- update, and curate catalog records in server-authorized administrative workflows.
DROP POLICY IF EXISTS "Backend service manages opportunities" ON public.opportunities;
CREATE POLICY "Backend service manages opportunities" ON public.opportunities
    FOR ALL TO hackforge_backend
    USING (true)
    WITH CHECK (true);

DROP POLICY IF EXISTS "Backend service manages sources" ON public.opportunity_sources;
CREATE POLICY "Backend service manages sources" ON public.opportunity_sources
    FOR ALL TO hackforge_backend
    USING (true)
    WITH CHECK (true);

DROP POLICY IF EXISTS "Backend service manages rules" ON public.eligibility_rules;
CREATE POLICY "Backend service manages rules" ON public.eligibility_rules
    FOR ALL TO hackforge_backend
    USING (true)
    WITH CHECK (true);

DROP POLICY IF EXISTS "Backend service manages evidence" ON public.requirement_evidence;
CREATE POLICY "Backend service manages evidence" ON public.requirement_evidence
    FOR ALL TO hackforge_backend
    USING (true)
    WITH CHECK (true);

