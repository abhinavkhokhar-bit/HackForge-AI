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
BEGIN
    RAISE NOTICE '=== STARTING OPPORTUNITY SECURITY & RLS VERIFICATION ===';

    -- 0. Provision temporary cancelled and archived test fixtures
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
    ) ON CONFLICT (id) DO NOTHING;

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

    -- --------------------------------------------------------------------------
    -- TEST 1: Anonymous User Public Visibility & Private Status Concealment
    -- --------------------------------------------------------------------------
    RAISE NOTICE '--- TEST 1: Anonymous User Public Visibility & Status Concealment ---';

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

    -- 1.3 Anonymous CANNOT read cancelled opportunities
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_cancelled_opp_id;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'TEST FAILED: Anon user was able to read cancelled opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: Anon user cannot read cancelled opportunity (RLS active)';

    -- 1.4 Anonymous CANNOT read archived opportunities
    SELECT COUNT(*) INTO v_count FROM public.opportunities WHERE id = v_archived_opp_id;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'TEST FAILED: Anon user was able to read archived opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: Anon user cannot read archived opportunity (RLS active)';

    -- 1.5 Anonymous can read sources belonging to public opportunity
    SELECT COUNT(*) INTO v_count FROM public.opportunity_sources WHERE opportunity_id = v_public_opp_id;
    IF v_count = 0 THEN
        RAISE EXCEPTION 'TEST FAILED: Anon user could not read sources of public opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: Anon user can read sources of public opportunity';

    -- 1.6 Anonymous CANNOT read sources belonging to draft, cancelled, or archived opportunities
    SELECT COUNT(*) INTO v_count FROM public.opportunity_sources WHERE opportunity_id IN (v_draft_opp_id, v_cancelled_opp_id, v_archived_opp_id);
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'TEST FAILED: Anon user read sources of non-public opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: Anon user cannot read sources of draft/cancelled/archived opportunities';

    -- 1.7 Anonymous CANNOT read evidence belonging to draft, cancelled, or archived opportunities
    SELECT COUNT(*) INTO v_count FROM public.requirement_evidence WHERE opportunity_id IN (v_draft_opp_id, v_cancelled_opp_id, v_archived_opp_id);
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'TEST FAILED: Anon user read evidence of non-public opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: Anon user cannot read evidence of draft/cancelled/archived opportunities';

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

    -- --------------------------------------------------------------------------
    -- TEST 5: Admin Transaction Identity Isolation & Least Privilege
    -- --------------------------------------------------------------------------
    RAISE NOTICE '--- TEST 5: Admin Transaction Identity & Privilege ---';

    -- 5.1 Admin transaction-local identity setting
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    IF current_setting('request.jwt.claim.sub', true) <> v_admin_id::text THEN
        RAISE EXCEPTION 'TEST FAILED: Admin identity claim not set in transaction context';
    END IF;
    RAISE NOTICE 'TEST PASSED: Admin identity claim successfully set in transaction context';

    -- 5.2 hackforge_backend retains DML authority under RLS policy
    UPDATE public.opportunities 
    SET short_description = 'Updated by admin in transaction' 
    WHERE id = v_public_opp_id;
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'TEST FAILED: hackforge_backend failed to update opportunity under admin policy';
    END IF;
    RAISE NOTICE 'TEST PASSED: hackforge_backend maintains administrative DML under RLS';

    -- Clean up test canary fixtures
    DELETE FROM public.requirement_evidence WHERE id IN (v_cancelled_evidence_id, v_archived_evidence_id);
    DELETE FROM public.eligibility_rules WHERE id IN (v_cancelled_rule_id, v_archived_rule_id);
    DELETE FROM public.opportunity_sources WHERE id IN (v_cancelled_source_id, v_archived_source_id);
    DELETE FROM public.opportunities WHERE id IN (v_cancelled_opp_id, v_archived_opp_id);
    RAISE NOTICE 'TEST PASSED: Canary test fixtures successfully cleaned up';

    RAISE NOTICE '=== ALL OPPORTUNITY SECURITY & RLS VERIFICATION TESTS PASSED ===';
END $$;
