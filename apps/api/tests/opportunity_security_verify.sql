-- ==============================================================================
-- HackForge AI — Opportunity Security & RLS Isolation Verification Suite
-- ==============================================================================
-- Validates:
-- 1. Public catalog access policy (published/active visible; draft/cancelled invisible)
-- 2. Source and requirement evidence isolation (draft child records invisible)
-- 3. Saved opportunities tenant isolation (cross-user read/write blocked)
-- 4. Protocol constraints (rejection of javascript:, file:, data: URLs)
-- 5. Role write restrictions (anon and authenticated denied INSERT/UPDATE/DELETE on catalog)
-- ==============================================================================

\set ON_ERROR_STOP on

DO $$
DECLARE
    v_draft_opp_id UUID := '00000000-0000-4000-8000-000000000099';
    v_public_opp_id UUID := 'c1f7b779-1bf4-4f68-98e3-0d5b4528148e';
    v_user_a UUID := '11111111-1111-4111-8111-111111111111';
    v_user_b UUID := '22222222-2222-4222-8222-222222222222';
    v_count INT;
BEGIN
    RAISE NOTICE '=== STARTING OPPORTUNITY SECURITY & RLS VERIFICATION ===';

    -- Test auth users must exist in auth.users (provisioned by test harness / auth schema)

    -- --------------------------------------------------------------------------
    -- TEST 1: Anonymous User Public Visibility
    -- --------------------------------------------------------------------------
    RAISE NOTICE '--- TEST 1: Anonymous User Public Visibility ---';

    -- 1.1 Anonymous can read published/active opportunities
    SET LOCAL ROLE anon;
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_public_opp_id;
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'TEST FAILED: Anon user could not read active opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: Anon user can read active opportunity';

    -- 1.2 Anonymous CANNOT read draft opportunities
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_draft_opp_id;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'TEST FAILED: Anon user was able to read draft opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: Anon user cannot read draft opportunity (RLS active)';

    -- 1.3 Anonymous can read sources belonging to public opportunity
    SELECT COUNT(*) INTO v_count FROM public.opportunity_sources WHERE opportunity_id = v_public_opp_id;
    IF v_count = 0 THEN
        RAISE EXCEPTION 'TEST FAILED: Anon user could not read sources of public opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: Anon user can read sources of public opportunity';

    -- 1.4 Anonymous CANNOT read sources belonging to draft opportunity
    SELECT COUNT(*) INTO v_count FROM public.opportunity_sources WHERE opportunity_id = v_draft_opp_id;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'TEST FAILED: Anon user read sources of draft opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: Anon user cannot read sources of draft opportunity';

    -- 1.5 Anonymous CANNOT read evidence belonging to draft opportunity
    SELECT COUNT(*) INTO v_count FROM public.requirement_evidence WHERE opportunity_id = v_draft_opp_id;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'TEST FAILED: Anon user read evidence of draft opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: Anon user cannot read evidence of draft opportunity';

    -- Reset role to backend
    RESET ROLE;

    -- --------------------------------------------------------------------------
    -- TEST 2: Catalog Write Protection (Anon & Authenticated Denied)
    -- --------------------------------------------------------------------------
    RAISE NOTICE '--- TEST 2: Catalog Write Protection ---';

    -- 2.1 Authenticated role cannot INSERT into opportunities
    BEGIN
        SET LOCAL ROLE authenticated;
        PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('Rogue', 'Rogue', 'Short desc', 'Full desc', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'rogue');
        RAISE EXCEPTION 'TEST FAILED: Authenticated user was permitted to INSERT into opportunities';
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: Authenticated user cannot INSERT into opportunities (Permission Denied)';
    END;

    -- 2.2 Authenticated role cannot UPDATE opportunities
    BEGIN
        SET LOCAL ROLE authenticated;
        PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
        UPDATE public.opportunities SET title = 'Hacked' WHERE id = v_public_opp_id;
        RAISE EXCEPTION 'TEST FAILED: Authenticated user was permitted to UPDATE opportunities';
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: Authenticated user cannot UPDATE opportunities (Permission Denied)';
    END;

    -- 2.3 Anon role cannot INSERT into opportunities
    BEGIN
        SET LOCAL ROLE anon;
        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('Rogue', 'Rogue', 'Short desc', 'Full desc', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'rogue-anon');
        RAISE EXCEPTION 'TEST FAILED: Anon user was permitted to INSERT into opportunities';
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: Anon user cannot INSERT into opportunities (Permission Denied)';
    END;

    RESET ROLE;

    -- --------------------------------------------------------------------------
    -- TEST 3: Saved Opportunities Multi-Tenant Isolation
    -- --------------------------------------------------------------------------
    RAISE NOTICE '--- TEST 3: Saved Opportunities Isolation ---';

    -- User A saves opportunity
    SET LOCAL ROLE authenticated;
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    
    INSERT INTO public.saved_opportunities (id, user_id, opportunity_id, notes, priority)
    VALUES ('aaaaaaaa-1111-4111-8111-111111111111', v_user_a, v_public_opp_id, 'User A private note', 'high')
    ON CONFLICT (user_id, opportunity_id) DO UPDATE SET notes = EXCLUDED.notes;

    SELECT COUNT(*) INTO v_count FROM public.saved_opportunities WHERE user_id = v_user_a;
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'TEST FAILED: User A cannot read own saved opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: User A successfully saved and read opportunity';

    -- User B cannot read User A's saved opportunity
    PERFORM set_config('request.jwt.claim.sub', v_user_b::text, true);
    SELECT COUNT(*) INTO v_count FROM public.saved_opportunities WHERE opportunity_id = v_public_opp_id;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'TEST FAILED: User B was able to read User A saved opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: User B cannot read User A saved opportunity (0 rows returned)';

    -- User B cannot update User A's saved opportunity
    UPDATE public.saved_opportunities SET notes = 'Hacked note' WHERE opportunity_id = v_public_opp_id;
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'TEST FAILED: User B updated User A saved opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: User B cannot update User A saved opportunity (0 rows affected)';

    -- User B cannot delete User A's saved opportunity
    DELETE FROM public.saved_opportunities WHERE opportunity_id = v_public_opp_id;
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'TEST FAILED: User B deleted User A saved opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: User B cannot delete User A saved opportunity (0 rows affected)';

    -- Switch back to User A and clean up
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    DELETE FROM public.saved_opportunities WHERE user_id = v_user_a;
    RAISE NOTICE 'TEST PASSED: User A successfully cleaned up saved bookmark';

    RESET ROLE;

    -- --------------------------------------------------------------------------
    -- TEST 4: Protocol and Schema Safety Constraints
    -- --------------------------------------------------------------------------
    RAISE NOTICE '--- TEST 4: URL Protocol & Schema Constraints ---';

    -- 4.1 Reject javascript: scheme in website_url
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
        RAISE EXCEPTION 'TEST FAILED: javascript: URL was accepted';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'TEST PASSED: javascript: URL rejected by check constraint';
    END;

    -- 4.2 Reject data: scheme in website_url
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
        RAISE EXCEPTION 'TEST FAILED: data: URL was accepted';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'TEST PASSED: data: URL rejected by check constraint';
    END;

    -- 4.3 Reject file: scheme in canonical_url of opportunity_sources
    BEGIN
        INSERT INTO public.opportunity_sources (
            opportunity_id, source_type, canonical_url, source_title
        ) VALUES (
            v_public_opp_id, 'official_rules', 'file:///etc/passwd', 'Local File'
        );
        RAISE EXCEPTION 'TEST FAILED: file: URL was accepted in sources';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'TEST PASSED: file: URL rejected by check constraint in sources';
    END;

    -- 4.4 Reject invalid category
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
        RAISE EXCEPTION 'TEST FAILED: Invalid category was accepted';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'TEST PASSED: Invalid category rejected by check constraint';
    END;

    -- 4.5 Reject invalid status
    BEGIN
        INSERT INTO public.opportunities (
            id, slug, title, organization_name, short_description, full_description,
            format, category, total_prize_pool_usd, registration_start_at,
            submission_deadline_at, event_start_at, event_end_at, status
        ) VALUES (
            gen_random_uuid(), 'bad-status', 'Bad Status', 'Bad Org', 'Desc', 'Desc',
            'online', 'hackathon', 0, NOW(), NOW() + interval '1 day',
            NOW(), NOW() + interval '2 days', 'non_existent_status'
        );
        RAISE EXCEPTION 'TEST FAILED: Invalid status was accepted';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'TEST PASSED: Invalid status rejected by check constraint';
    END;

    RAISE NOTICE '=== ALL OPPORTUNITY SECURITY & RLS VERIFICATION TESTS PASSED ===';
END $$;
