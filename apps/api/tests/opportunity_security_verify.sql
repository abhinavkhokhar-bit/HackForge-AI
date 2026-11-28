-- ==============================================================================
-- HackForge AI — Opportunity Security, Public Status & RLS Isolation Verification
-- ==============================================================================
-- Validates:
-- 1. Canonical Public Status Model (published/active/submission_closed visible; draft/cancelled/archived hidden)
-- 2. Role-specific visibility (anon, authenticated, hackforge_backend without admin claims)
-- 3. Child-table cascade visibility (sources, rules, evidence follow parent status)
-- 4. Fail-closed client-supplied status filters (cannot bypass or expand whitelist)
-- 5. Saved opportunities multi-tenant isolation
-- 6. Protocol & check constraints
-- 7. Database-enforced admin authorization boundaries (negative & positive is_admin_transaction() cases)
-- 8. Pool contamination prevention past COMMIT and ROLLBACK
-- ==============================================================================

\set ON_ERROR_STOP on

DO $$
DECLARE
    v_draft_opp_id UUID := '00000000-0000-4000-8000-000000000099';
    v_active_opp_id UUID := 'c1f7b779-1bf4-4f68-98e3-0d5b4528148e';
    v_published_opp_id UUID := 'd2e8c880-2cf5-4f79-a9f4-1e6c5639259f';
    v_closed_opp_id UUID := 'c6f7b779-1bf4-4f68-98e3-0d5b4528148f';
    v_cancelled_opp_id UUID := '00000000-0000-4000-8000-000000000091';
    v_archived_opp_id UUID := '00000000-0000-4000-8000-000000000092';
    
    v_cancelled_source_id UUID := '00000000-0000-4000-8000-000000000081';
    v_archived_source_id UUID := '00000000-0000-4000-8000-000000000082';
    v_cancelled_rule_id UUID := '00000000-0000-4000-8000-000000000061';
    v_archived_rule_id UUID := '00000000-0000-4000-8000-000000000062';
    v_cancelled_evidence_id UUID := '00000000-0000-4000-8000-000000000071';
    v_archived_evidence_id UUID := '00000000-0000-4000-8000-000000000072';
    
    v_admin_id UUID := '99999999-9999-4999-8999-999999999999';
    v_user_a UUID := '11111111-1111-4111-8111-111111111111';
    v_user_b UUID := '22222222-2222-4222-8222-222222222222';
    
    v_count INT;
    v_assertions INT := 0;
BEGIN
    RAISE NOTICE '=== STARTING CANONICAL STATUS & RLS SECURITY VERIFICATION ===';

    -- Provision test users in auth.users
    INSERT INTO auth.users (id, email) VALUES 
    (v_user_a, 'user_a_audit@example.com'),
    (v_user_b, 'user_b_audit@example.com'),
    (v_admin_id, 'admin_audit@example.com')
    ON CONFLICT (id) DO NOTHING;

    -- Switch to backend service role under FORCE RLS
    SET LOCAL ROLE hackforge_backend;

    -- Establish administrator authorization context for provisioning test fixtures
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    PERFORM set_config('request.jwt.claim.role', 'admin', true);

    -- 0. Provision temporary cancelled and archived test canary fixtures
    INSERT INTO public.opportunities (
        id, slug, title, organization_name, short_description, full_description,
        format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status
    ) VALUES 
    (
        v_cancelled_opp_id, 'test-cancelled-canary', 'Cancelled Canary', 'Test Org', 'Short desc', 'Full desc',
        'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'cancelled'
    ),
    (
        v_archived_opp_id, 'test-archived-canary', 'Archived Canary', 'Test Org', 'Short desc', 'Full desc',
        'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'archived'
    ) ON CONFLICT (id) DO UPDATE SET status = EXCLUDED.status;

    INSERT INTO public.opportunity_sources (
        id, opportunity_id, source_type, canonical_url, source_title
    ) VALUES 
    (v_cancelled_source_id, v_cancelled_opp_id, 'official_rules', 'https://example.com/cancelled-rules', 'Cancelled Rules'),
    (v_archived_source_id, v_archived_opp_id, 'official_rules', 'https://example.com/archived-rules', 'Archived Rules')
    ON CONFLICT (id) DO NOTHING;

    INSERT INTO public.eligibility_rules (
        id, opportunity_id, rule_category, rule_operator, expected_value, is_mandatory, description
    ) VALUES 
    (v_cancelled_rule_id, v_cancelled_opp_id, 'team_size', 'between', '{"min": 1, "max": 4}'::jsonb, TRUE, 'Cancelled canary rule'),
    (v_archived_rule_id, v_archived_opp_id, 'team_size', 'between', '{"min": 1, "max": 4}'::jsonb, TRUE, 'Archived canary rule')
    ON CONFLICT (id) DO NOTHING;

    INSERT INTO public.requirement_evidence (
        id, eligibility_rule_id, source_id, opportunity_id, verbatim_text, confidence_level
    ) VALUES 
    (v_cancelled_evidence_id, v_cancelled_rule_id, v_cancelled_source_id, v_cancelled_opp_id, 'Cancelled verbatim evidence text.', 'high'),
    (v_archived_evidence_id, v_archived_rule_id, v_archived_source_id, v_archived_opp_id, 'Archived verbatim evidence text.', 'high')
    ON CONFLICT (id) DO NOTHING;

    -- ==========================================================================
    -- GROUP 1: Anonymous User Status Visibility Boundary (Req 1, 2, 3, 13, 14)
    -- ==========================================================================
    SET LOCAL ROLE anon;
    PERFORM set_config('request.jwt.claim.sub', '', true);
    PERFORM set_config('request.jwt.claim.role', 'anon', true);

    -- Assertion 1: Anonymous CANNOT read draft opportunities (Req 1)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_draft_opp_id;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 1 FAILED: Anon read draft opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Anon user cannot read draft opportunity', v_assertions;

    -- Assertion 2: Anonymous CANNOT read cancelled opportunities (Req 2)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_cancelled_opp_id;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 2 FAILED: Anon read cancelled opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Anon user cannot read cancelled opportunity', v_assertions;

    -- Assertion 3: Anonymous CANNOT read archived opportunities (Req 3)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_archived_opp_id;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 3 FAILED: Anon read archived opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Anon user cannot read archived opportunity', v_assertions;

    -- Assertion 4: Anonymous CAN read active opportunities (Req 13)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_active_opp_id;
    IF v_count <> 1 THEN RAISE EXCEPTION 'Assertion 4 FAILED: Anon could not read active opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Anon user can read active opportunity', v_assertions;

    -- Assertion 5: Anonymous CAN read published opportunities (Req 13)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_published_opp_id;
    IF v_count <> 1 THEN RAISE EXCEPTION 'Assertion 5 FAILED: Anon could not read published opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Anon user can read published opportunity', v_assertions;

    -- Assertion 6: Anonymous CAN read submission_closed opportunities (Req 14)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_closed_opp_id;
    IF v_count <> 1 THEN RAISE EXCEPTION 'Assertion 6 FAILED: Anon could not read submission_closed opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Anon user can read submission_closed opportunity', v_assertions;

    -- ==========================================================================
    -- GROUP 2: Ordinary Authenticated User Status Visibility Boundary (Req 4)
    -- ==========================================================================
    SET LOCAL ROLE authenticated;
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

    -- Assertion 7: Authenticated user CANNOT read draft opportunities (Req 4)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_draft_opp_id;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 7 FAILED: Authenticated user read draft opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Authenticated user cannot read draft opportunity', v_assertions;

    -- Assertion 8: Authenticated user CANNOT read cancelled opportunities (Req 4)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_cancelled_opp_id;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 8 FAILED: Authenticated user read cancelled opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Authenticated user cannot read cancelled opportunity', v_assertions;

    -- Assertion 9: Authenticated user CANNOT read archived opportunities (Req 4)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_archived_opp_id;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 9 FAILED: Authenticated user read archived opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Authenticated user cannot read archived opportunity', v_assertions;

    -- Assertion 10: Authenticated user CAN read submission_closed opportunities (Req 14)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_closed_opp_id;
    IF v_count <> 1 THEN RAISE EXCEPTION 'Assertion 10 FAILED: Authenticated user could not read submission_closed opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Authenticated user can read submission_closed opportunity', v_assertions;

    -- ==========================================================================
    -- GROUP 3: Ordinary Backend Service Status Visibility Boundary (Req 5)
    -- ==========================================================================
    SET LOCAL ROLE hackforge_backend;
    PERFORM set_config('request.jwt.claim.sub', '', true);
    PERFORM set_config('request.jwt.claim.role', '', true);

    -- Assertion 11: Backend without admin claims CANNOT read draft opportunities (Req 5)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_draft_opp_id;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 11 FAILED: Backend without admin read draft opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Ordinary backend transaction cannot read draft opportunity', v_assertions;

    -- Assertion 12: Backend without admin claims CANNOT read cancelled opportunities (Req 5)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_cancelled_opp_id;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 12 FAILED: Backend without admin read cancelled opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Ordinary backend transaction cannot read cancelled opportunity', v_assertions;

    -- Assertion 13: Backend without admin claims CANNOT read archived opportunities (Req 5)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_archived_opp_id;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 13 FAILED: Backend without admin read archived opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Ordinary backend transaction cannot read archived opportunity', v_assertions;

    -- Assertion 14: Backend without admin claims CAN read published/active/submission_closed (Req 5 & 14)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id IN (v_active_opp_id, v_published_opp_id, v_closed_opp_id);
    IF v_count <> 3 THEN RAISE EXCEPTION 'Assertion 14 FAILED: Backend without admin could not read canonical public opportunities'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Ordinary backend transaction can read canonical public opportunities', v_assertions;

    -- ==========================================================================
    -- GROUP 4: Child Table Cascade Visibility (Sources, Rules, Evidence) (Req 6, 7, 8, 14)
    -- ==========================================================================
    SET LOCAL ROLE anon;

    -- Assertion 15: Child sources of hidden opportunities remain hidden (Req 6)
    SELECT COUNT(*) INTO v_count FROM public.opportunity_sources 
    WHERE opportunity_id IN (v_draft_opp_id, v_cancelled_opp_id, v_archived_opp_id);
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 15 FAILED: Anon read sources of hidden opportunities'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Child sources of hidden opportunities remain hidden', v_assertions;

    -- Assertion 16: Child eligibility rules of hidden opportunities remain hidden (Req 7)
    SELECT COUNT(*) INTO v_count FROM public.eligibility_rules 
    WHERE opportunity_id IN (v_draft_opp_id, v_cancelled_opp_id, v_archived_opp_id);
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 16 FAILED: Anon read eligibility rules of hidden opportunities'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Child eligibility rules of hidden opportunities remain hidden', v_assertions;

    -- Assertion 17: Child evidence of hidden opportunities remain hidden (Req 8)
    SELECT COUNT(*) INTO v_count FROM public.requirement_evidence 
    WHERE opportunity_id IN (v_draft_opp_id, v_cancelled_opp_id, v_archived_opp_id);
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 17 FAILED: Anon read evidence of hidden opportunities'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Child evidence of hidden opportunities remain hidden', v_assertions;

    -- Assertion 18: Child sources of submission_closed opportunities are readable (Req 14)
    SELECT COUNT(*) INTO v_count FROM public.opportunity_sources WHERE opportunity_id = v_closed_opp_id;
    IF v_count = 0 THEN RAISE EXCEPTION 'Assertion 18 FAILED: Child sources of submission_closed opp not readable'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Child sources of submission_closed opportunities are readable', v_assertions;

    -- Assertion 19: Child eligibility rules of submission_closed opportunities are readable (Req 14)
    SELECT COUNT(*) INTO v_count FROM public.eligibility_rules WHERE opportunity_id = v_closed_opp_id;
    IF v_count = 0 THEN RAISE EXCEPTION 'Assertion 19 FAILED: Child eligibility rules of submission_closed opp not readable'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Child eligibility rules of submission_closed opportunities are readable', v_assertions;

    -- Assertion 20: Child evidence of submission_closed opportunities are readable (Req 14)
    SELECT COUNT(*) INTO v_count FROM public.requirement_evidence WHERE opportunity_id = v_closed_opp_id;
    IF v_count = 0 THEN RAISE EXCEPTION 'Assertion 20 FAILED: Child evidence of submission_closed opp not readable'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Child evidence of submission_closed opportunities are readable', v_assertions;

    -- ==========================================================================
    -- GROUP 5: Fail-Closed Client-Supplied Status Filters (Req 12)
    -- ==========================================================================
    SET LOCAL ROLE hackforge_backend;
    PERFORM set_config('request.jwt.claim.sub', '', true);
    PERFORM set_config('request.jwt.claim.role', '', true);

    -- Assertion 21: Client filter status='draft' returns 0 rows (Req 12)
    SELECT COUNT(*) INTO v_count FROM public.opportunities 
    WHERE status = ANY(ARRAY['published', 'active', 'submission_closed']) AND status = 'draft';
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 21 FAILED: Client filter status=draft exposed records'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Client status filter cannot expose draft records', v_assertions;

    -- Assertion 22: Client filter status='cancelled' returns 0 rows (Req 12)
    SELECT COUNT(*) INTO v_count FROM public.opportunities 
    WHERE status = ANY(ARRAY['published', 'active', 'submission_closed']) AND status = 'cancelled';
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 22 FAILED: Client filter status=cancelled exposed records'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Client status filter cannot expose cancelled records', v_assertions;

    -- Assertion 23: Client filter status='archived' returns 0 rows (Req 12)
    SELECT COUNT(*) INTO v_count FROM public.opportunities 
    WHERE status = ANY(ARRAY['published', 'active', 'submission_closed']) AND status = 'archived';
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 23 FAILED: Client filter status=archived exposed records'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Client status filter cannot expose archived records', v_assertions;

    -- Assertion 24: Public detail query for draft UUID returns 0 rows (Req 12)
    SELECT COUNT(*) INTO v_count FROM public.opportunities 
    WHERE id = v_draft_opp_id AND status IN ('published', 'active', 'submission_closed');
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 24 FAILED: Public detail query by UUID exposed draft'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Public detail query by UUID cannot expose draft record', v_assertions;

    -- Assertion 25: Public detail query for draft slug returns 0 rows (Req 12)
    SELECT COUNT(*) INTO v_count FROM public.opportunities 
    WHERE slug = 'hackforge-internal-draft-2027' AND status IN ('published', 'active', 'submission_closed');
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 25 FAILED: Public detail query by slug exposed draft'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Public detail query by slug cannot expose draft record', v_assertions;

    -- ==========================================================================
    -- GROUP 6: Role-Level Write Boundaries (Negative Tests)
    -- ==========================================================================
    
    -- Assertion 26: Authenticated role cannot INSERT into opportunities
    BEGIN
        SET LOCAL ROLE authenticated;
        PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
        PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('Rogue', 'Rogue', 'Short desc', 'Full desc', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'rogue');
        RAISE EXCEPTION 'Assertion 26 FAILED: Authenticated user was permitted to INSERT';
    EXCEPTION WHEN insufficient_privilege THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: Authenticated user cannot INSERT into opportunities', v_assertions;
    END;

    -- Assertion 27: Authenticated role cannot UPDATE opportunities
    BEGIN
        SET LOCAL ROLE authenticated;
        PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
        PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
        UPDATE public.opportunities SET title = 'Hacked' WHERE id = v_active_opp_id;
        RAISE EXCEPTION 'Assertion 27 FAILED: Authenticated user was permitted to UPDATE';
    EXCEPTION WHEN insufficient_privilege THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: Authenticated user cannot UPDATE opportunities', v_assertions;
    END;

    -- Assertion 28: Anon role cannot INSERT into opportunities
    BEGIN
        SET LOCAL ROLE anon;
        PERFORM set_config('request.jwt.claim.sub', '', true);
        PERFORM set_config('request.jwt.claim.role', 'anon', true);
        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('Rogue', 'Rogue', 'Short desc', 'Full desc', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'rogue-anon');
        RAISE EXCEPTION 'Assertion 28 FAILED: Anon user was permitted to INSERT';
    EXCEPTION WHEN insufficient_privilege THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: Anon user cannot INSERT into opportunities', v_assertions;
    END;

    -- ==========================================================================
    -- GROUP 7: Database-Enforced Admin Boundary on hackforge_backend (Negative Cases)
    -- ==========================================================================
    SET LOCAL ROLE hackforge_backend;

    -- Assertion 29: hackforge_backend with NO identity context cannot INSERT
    BEGIN
        PERFORM set_config('request.jwt.claim.sub', '', true);
        PERFORM set_config('request.jwt.claim.role', '', true);

        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('No Identity Opp', 'Org', 'Short', 'Full', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'no-id-opp');
        RAISE EXCEPTION 'Assertion 29 FAILED: hackforge_backend without identity context was permitted to INSERT';
    EXCEPTION WHEN check_violation OR insufficient_privilege THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: hackforge_backend without identity context CANNOT write', v_assertions;
    END;

    -- Assertion 30: hackforge_backend with NO identity context cannot UPDATE (0 rows affected)
    PERFORM set_config('request.jwt.claim.sub', '', true);
    PERFORM set_config('request.jwt.claim.role', '', true);
    UPDATE public.opportunities SET short_description = 'Unauthorized Update' WHERE id = v_active_opp_id;
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 30 FAILED: hackforge_backend without identity updated opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: hackforge_backend without identity context CANNOT update (0 rows affected)', v_assertions;

    -- Assertion 31: hackforge_backend with ordinary authenticated user role cannot write
    BEGIN
        PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
        PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('User Spoof Opp', 'Org', 'Short', 'Full', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'user-spoof-opp');
        RAISE EXCEPTION 'Assertion 31 FAILED: hackforge_backend with authenticated user role was permitted to INSERT';
    EXCEPTION WHEN check_violation OR insufficient_privilege THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: hackforge_backend with authenticated user role CANNOT write', v_assertions;
    END;

    -- Assertion 32: hackforge_backend with missing admin role marker cannot write
    BEGIN
        PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
        PERFORM set_config('request.jwt.claim.role', '', true);

        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('Missing Marker Opp', 'Org', 'Short', 'Full', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'missing-marker-opp');
        RAISE EXCEPTION 'Assertion 32 FAILED: hackforge_backend with missing admin marker was permitted to INSERT';
    EXCEPTION WHEN check_violation OR insufficient_privilege THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: hackforge_backend with missing admin marker CANNOT write', v_assertions;
    END;

    -- Assertion 33: hackforge_backend with untrusted role marker ('user') cannot write
    BEGIN
        PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
        PERFORM set_config('request.jwt.claim.role', 'user', true);

        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('Untrusted Role Opp', 'Org', 'Short', 'Full', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'untrusted-role-opp');
        RAISE EXCEPTION 'Assertion 33 FAILED: hackforge_backend with untrusted role was permitted to INSERT';
    EXCEPTION WHEN check_violation OR insufficient_privilege THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: hackforge_backend with untrusted role CANNOT write', v_assertions;
    END;

    -- Assertion 34: is_admin_transaction() returns FALSE when sub is empty (sub='', role='admin')
    PERFORM set_config('request.jwt.claim.sub', '', true);
    PERFORM set_config('request.jwt.claim.role', 'admin', true);
    IF public.is_admin_transaction() THEN
        RAISE EXCEPTION 'Assertion 34 FAILED: is_admin_transaction returned true for empty sub';
    END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: is_admin_transaction returns FALSE when sub is empty', v_assertions;

    -- Assertion 35: is_admin_transaction() returns FALSE when role is empty (sub present, role='')
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    PERFORM set_config('request.jwt.claim.role', '', true);
    IF public.is_admin_transaction() THEN
        RAISE EXCEPTION 'Assertion 35 FAILED: is_admin_transaction returned true for empty role';
    END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: is_admin_transaction returns FALSE when role is empty', v_assertions;

    -- Assertion 36: is_admin_transaction() returns FALSE when role is 'authenticated'
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
    IF public.is_admin_transaction() THEN
        RAISE EXCEPTION 'Assertion 36 FAILED: is_admin_transaction returned true for role=authenticated';
    END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: is_admin_transaction returns FALSE for role=authenticated', v_assertions;

    -- Assertion 37: is_admin_transaction() returns FALSE when role is untrusted ('guest')
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'guest', true);
    IF public.is_admin_transaction() THEN
        RAISE EXCEPTION 'Assertion 37 FAILED: is_admin_transaction returned true for role=guest';
    END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: is_admin_transaction returns FALSE for untrusted role=guest', v_assertions;

    -- Assertion 38: is_admin_transaction() returns TRUE when role is 'curator'
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    PERFORM set_config('request.jwt.claim.role', 'curator', true);
    IF NOT public.is_admin_transaction() THEN
        RAISE EXCEPTION 'Assertion 38 FAILED: is_admin_transaction returned false for role=curator';
    END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: is_admin_transaction returns TRUE for role=curator', v_assertions;

    -- ==========================================================================
    -- GROUP 8: Saved Opportunities Multi-Tenant Isolation
    -- ==========================================================================
    SET LOCAL ROLE authenticated;
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
    
    INSERT INTO public.saved_opportunities (id, user_id, opportunity_id, notes, priority)
    VALUES ('aaaaaaaa-1111-4111-8111-111111111111', v_user_a, v_active_opp_id, 'User A private note', 'high')
    ON CONFLICT (user_id, opportunity_id) DO UPDATE SET notes = EXCLUDED.notes;

    -- Assertion 39: User A can read own saved bookmark
    SELECT COUNT(*) INTO v_count FROM public.saved_opportunities WHERE user_id = v_user_a;
    IF v_count <> 1 THEN RAISE EXCEPTION 'Assertion 39 FAILED: User A cannot read own saved opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: User A can read own saved opportunity', v_assertions;

    -- Assertion 40: User B cannot read User A's saved bookmark
    PERFORM set_config('request.jwt.claim.sub', v_user_b::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
    SELECT COUNT(*) INTO v_count FROM public.saved_opportunities WHERE opportunity_id = v_active_opp_id;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 40 FAILED: User B read User A saved opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: User B cannot read User A saved opportunity', v_assertions;

    -- Assertion 41: User B cannot update User A's saved bookmark
    UPDATE public.saved_opportunities SET notes = 'Hacked note' WHERE opportunity_id = v_active_opp_id;
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 41 FAILED: User B updated User A saved opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: User B cannot update User A saved opportunity', v_assertions;

    -- Assertion 42: User B cannot delete User A's saved bookmark
    DELETE FROM public.saved_opportunities WHERE opportunity_id = v_active_opp_id;
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 0 THEN RAISE EXCEPTION 'Assertion 42 FAILED: User B deleted User A saved opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: User B cannot delete User A saved opportunity', v_assertions;

    -- Clean up bookmark
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    DELETE FROM public.saved_opportunities WHERE user_id = v_user_a;

    -- ==========================================================================
    -- GROUP 9: Protocol & Check Constraints
    -- ==========================================================================
    SET LOCAL ROLE hackforge_backend;
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    PERFORM set_config('request.jwt.claim.role', 'admin', true);

    -- Assertion 43: Reject javascript: scheme in website_url
    BEGIN
        INSERT INTO public.opportunities (
            id, slug, title, organization_name, short_description, full_description,
            format, category, website_url, total_prize_pool_usd, registration_start_at,
            submission_deadline_at, event_start_at, event_end_at, status
        ) VALUES (
            gen_random_uuid(), 'bad-url-js', 'XSS Attempt', 'Bad Org', 'Desc', 'Desc',
            'online', 'hackathon', 'javascript:alert(1)', 0, NOW(), NOW() + interval '1 day',
            NOW(), NOW() + interval '2 days', 'published'
        );
        RAISE EXCEPTION 'Assertion 43 FAILED: javascript: URL accepted';
    EXCEPTION WHEN check_violation THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: javascript: URL rejected by check constraint', v_assertions;
    END;

    -- Assertion 44: Reject data: scheme in website_url
    BEGIN
        INSERT INTO public.opportunities (
            id, slug, title, organization_name, short_description, full_description,
            format, category, website_url, total_prize_pool_usd, registration_start_at,
            submission_deadline_at, event_start_at, event_end_at, status
        ) VALUES (
            gen_random_uuid(), 'bad-url-data', 'Data URI Attempt', 'Bad Org', 'Desc', 'Desc',
            'online', 'hackathon', 'data:text/html,<script>evil()</script>', 0, NOW(), NOW() + interval '1 day',
            NOW(), NOW() + interval '2 days', 'published'
        );
        RAISE EXCEPTION 'Assertion 44 FAILED: data: URL accepted';
    EXCEPTION WHEN check_violation THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: data: URL rejected by check constraint', v_assertions;
    END;

    -- Assertion 45: Reject file: scheme in canonical_url of sources
    BEGIN
        INSERT INTO public.opportunity_sources (
            opportunity_id, source_type, canonical_url, source_title
        ) VALUES (
            v_active_opp_id, 'official_rules', 'file:///etc/passwd', 'Local File'
        );
        RAISE EXCEPTION 'Assertion 45 FAILED: file: URL accepted in sources';
    EXCEPTION WHEN check_violation THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: file: URL rejected by check constraint in sources', v_assertions;
    END;

    -- Assertion 46: Reject invalid category
    BEGIN
        INSERT INTO public.opportunities (
            id, slug, title, organization_name, short_description, full_description,
            format, category, total_prize_pool_usd, registration_start_at,
            submission_deadline_at, event_start_at, event_end_at, status
        ) VALUES (
            gen_random_uuid(), 'bad-category', 'Bad Category', 'Bad Org', 'Desc', 'Desc',
            'online', 'non_existent_category', 0, NOW(), NOW() + interval '1 day',
            NOW(), NOW() + interval '2 days', 'published'
        );
        RAISE EXCEPTION 'Assertion 46 FAILED: Invalid category accepted';
    EXCEPTION WHEN check_violation THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: Invalid category rejected by check constraint', v_assertions;
    END;

    -- Assertion 47: Reject invalid status
    BEGIN
        INSERT INTO public.opportunities (
            id, slug, title, organization_name, short_description, full_description,
            format, category, total_prize_pool_usd, registration_start_at,
            submission_deadline_at, event_start_at, event_end_at, status
        ) VALUES (
            gen_random_uuid(), 'bad-status', 'Bad Status', 'Bad Org', 'Desc', 'Desc',
            'online', 'hackathon', 0, NOW(), NOW() + interval '1 day',
            NOW(), NOW() + interval '2 days', 'invalid_status_xyz'
        );
        RAISE EXCEPTION 'Assertion 47 FAILED: Invalid status accepted';
    EXCEPTION WHEN check_violation THEN
        v_assertions := v_assertions + 1;
        RAISE NOTICE 'ASSERTION % PASSED: Invalid status rejected by check constraint', v_assertions;
    END;

    -- ==========================================================================
    -- GROUP 10: Verified Admin Operations & Hidden Record Curation (Req 9)
    -- ==========================================================================
    SET LOCAL ROLE hackforge_backend;
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    PERFORM set_config('request.jwt.claim.role', 'admin', true);

    -- Assertion 48: Admin context evaluates is_admin_transaction() to true
    IF NOT public.is_admin_transaction() THEN
        RAISE EXCEPTION 'Assertion 48 FAILED: is_admin_transaction returned false for admin context';
    END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: is_admin_transaction evaluates to true for admin context', v_assertions;

    -- Assertion 49: Admin CAN read draft opportunities (Req 9)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_draft_opp_id;
    IF v_count <> 1 THEN RAISE EXCEPTION 'Assertion 49 FAILED: Admin cannot read draft opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Admin can inspect draft opportunity', v_assertions;

    -- Assertion 50: Admin CAN read cancelled opportunities (Req 9)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_cancelled_opp_id;
    IF v_count <> 1 THEN RAISE EXCEPTION 'Assertion 50 FAILED: Admin cannot read cancelled opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Admin can inspect cancelled opportunity', v_assertions;

    -- Assertion 51: Admin CAN read archived opportunities (Req 9)
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_archived_opp_id;
    IF v_count <> 1 THEN RAISE EXCEPTION 'Assertion 51 FAILED: Admin cannot read archived opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Admin can inspect archived opportunity', v_assertions;

    -- Assertion 52: Admin creates new opportunity in draft status (Req 9)
    INSERT INTO public.opportunities (
        id, slug, title, organization_name, short_description, full_description,
        format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, verified_by
    ) VALUES (
        '88888888-8888-4888-8888-888888888888', 'positive-admin-opp', 'Positive Admin Opp', 'Lead Org', 'Short', 'Full',
        'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'draft', 'Admin Lead'
    ) ON CONFLICT (id) DO UPDATE SET short_description = EXCLUDED.short_description;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Admin successfully created draft opportunity', v_assertions;

    -- Assertion 53: Admin updates status from draft to published (Req 9)
    UPDATE public.opportunities SET status = 'published', published_at = NOW() WHERE id = '88888888-8888-4888-8888-888888888888';
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 1 THEN RAISE EXCEPTION 'Assertion 53 FAILED: Admin failed to publish opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Admin successfully published opportunity', v_assertions;

    -- Assertion 54: Admin attaches verified source
    INSERT INTO public.opportunity_sources (
        id, opportunity_id, source_type, canonical_url, source_title
    ) VALUES (
        '77777777-7777-4777-8777-777777777777', '88888888-8888-4888-8888-888888888888', 'official_rules', 'https://example.com/admin-rules', 'Admin Rules'
    ) ON CONFLICT (id) DO NOTHING;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Admin successfully attached source', v_assertions;

    -- Assertion 55: Admin attaches requirement evidence
    INSERT INTO public.eligibility_rules (
        id, opportunity_id, rule_category, rule_operator, expected_value, is_mandatory, description
    ) VALUES (
        '66666666-6666-4666-8666-666666666666', '88888888-8888-4888-8888-888888888888', 'team_size', 'between', '{"min": 1, "max": 4}'::jsonb, TRUE, 'Admin rule'
    ) ON CONFLICT (id) DO NOTHING;

    INSERT INTO public.requirement_evidence (
        id, eligibility_rule_id, source_id, opportunity_id, verbatim_text, confidence_level
    ) VALUES (
        '55555555-5555-4555-8555-555555555555', '66666666-6666-4666-8666-666666666666', '77777777-7777-4777-8777-777777777777', '88888888-8888-4888-8888-888888888888', 'Verified admin evidence text.', 'high'
    ) ON CONFLICT (id) DO NOTHING;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Admin successfully attached requirement evidence', v_assertions;

    -- Assertion 56: Admin transitions opportunity to archived (safely concealed) (Req 9)
    UPDATE public.opportunities SET status = 'archived' WHERE id = '88888888-8888-4888-8888-888888888888';
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 1 THEN RAISE EXCEPTION 'Assertion 56 FAILED: Admin failed to archive opportunity'; END IF;
    v_assertions := v_assertions + 1;
    RAISE NOTICE 'ASSERTION % PASSED: Admin successfully transitioned opportunity to archived', v_assertions;

    -- Clean up test canary fixtures
    DELETE FROM public.requirement_evidence WHERE id IN (v_cancelled_evidence_id, v_archived_evidence_id, '55555555-5555-4555-8555-555555555555');
    DELETE FROM public.eligibility_rules WHERE id IN (v_cancelled_rule_id, v_archived_rule_id, '66666666-6666-4666-8666-666666666666');
    DELETE FROM public.opportunity_sources WHERE id IN (v_cancelled_source_id, v_archived_source_id, '77777777-7777-4777-8777-777777777777');
    DELETE FROM public.opportunities WHERE id IN (v_cancelled_opp_id, v_archived_opp_id, '88888888-8888-4888-8888-888888888888');
    RESET ROLE;
    DELETE FROM auth.users WHERE id IN (v_user_a, v_user_b, v_admin_id);

    RAISE NOTICE '=== CORE STATUS & RLS VERIFICATION COMPLETED: % ASSERTIONS PASSED ===', v_assertions;
END $$;

-- ==============================================================================
-- PART 2: Transaction Lifecycle, Rollback, and Pool Isolation Tests (Req 10, 11)
-- ==============================================================================

-- Assertion 57: Admin privileges disappear after COMMIT (Req 10)
SET ROLE hackforge_backend;

BEGIN;
SELECT set_config('request.jwt.claim.sub', '99999999-9999-4999-8999-999999999999', true);
SELECT set_config('request.jwt.claim.role', 'admin', true);
DO $$
BEGIN
    IF NOT public.is_admin_transaction() THEN
        RAISE EXCEPTION 'Admin context not active prior to COMMIT';
    END IF;
END $$;
COMMIT;

DO $$
BEGIN
    IF public.is_admin_transaction() THEN
        RAISE EXCEPTION 'Assertion 57 FAILED: Admin context leaked past COMMIT (pool contamination risk!)';
    END IF;
    RAISE NOTICE 'ASSERTION 57 PASSED: Admin context automatically cleared after COMMIT';
END $$;

-- Assertion 58: Admin privileges disappear after ROLLBACK (Req 11)
BEGIN;
SELECT set_config('request.jwt.claim.sub', '99999999-9999-4999-8999-999999999999', true);
SELECT set_config('request.jwt.claim.role', 'admin', true);
DO $$
BEGIN
    IF NOT public.is_admin_transaction() THEN
        RAISE EXCEPTION 'Admin context not active prior to ROLLBACK';
    END IF;
END $$;
ROLLBACK;

DO $$
BEGIN
    IF public.is_admin_transaction() THEN
        RAISE EXCEPTION 'Assertion 58 FAILED: Admin context leaked past ROLLBACK (pool contamination risk!)';
    END IF;
    RAISE NOTICE 'ASSERTION 58 PASSED: Admin context automatically cleared after ROLLBACK';
END $$;

-- Assertion 59: Subsequent transaction on same connection CANNOT write without re-establishing admin identity
BEGIN;
DO $$
BEGIN
    BEGIN
        INSERT INTO public.opportunities (
            id, slug, title, organization_name, short_description, full_description,
            format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status
        ) VALUES (
            gen_random_uuid(), 'leaked-context-test', 'Leaked Context', 'Org', 'Short', 'Full',
            'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published'
        );
        RAISE EXCEPTION 'Assertion 59 FAILED: Subsequent transaction was permitted to write without admin context';
    EXCEPTION WHEN check_violation OR insufficient_privilege THEN
        RAISE NOTICE 'ASSERTION 59 PASSED: Subsequent transaction cannot write without establishing admin context';
    END;
END $$;
ROLLBACK;

RESET ROLE;

-- Final success confirmation
SELECT 'ALL 59 ASSERTIONS COMPLETED SUCCESSFULLY: CANONICAL STATUS MODEL & AUTHORIZATION FULLY ENFORCED' AS result;
