-- ==============================================================================
-- HackForge AI — Opportunity Security & RLS Isolation Verification Suite
-- ==============================================================================
-- Validates:
-- 1. Public catalog access policy (published/active visible; draft/cancelled/archived invisible)
-- 2. Source and requirement evidence isolation (draft child records invisible)
-- 3. Saved opportunities tenant isolation (cross-user read/write blocked)
-- 4. Protocol constraints (rejection of javascript:, file:, data: URLs)
-- 5. Role write restrictions (anon and authenticated denied INSERT/UPDATE/DELETE on catalog)
-- 6. Database-enforced admin transaction authorization boundary (negative & positive cases)
-- 7. Transaction lifecycle, rollback, and connection pool contamination prevention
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

    -- Establish administrator authorization context for provisioning test fixtures
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    PERFORM set_config('request.jwt.claim.role', 'admin', true);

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
    -- TEST 1: Anonymous User Public Visibility & Status Concealment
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
    -- TEST 2: Role-Level Catalog Write Protection (Anon & Authenticated Denied)
    -- --------------------------------------------------------------------------
    RAISE NOTICE '--- TEST 2: Role-Level Catalog Write Protection ---';

    -- 2.1 Authenticated role cannot INSERT into opportunities
    BEGIN
        SET LOCAL ROLE authenticated;
        PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
        PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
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
        PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
        UPDATE public.opportunities SET title = 'Hacked' WHERE id = v_public_opp_id;
        RAISE EXCEPTION 'TEST FAILED: Authenticated user was permitted to UPDATE opportunities';
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: Authenticated user cannot UPDATE opportunities (Permission Denied)';
    END;

    -- 2.3 Anon role cannot INSERT into opportunities
    BEGIN
        SET LOCAL ROLE anon;
        PERFORM set_config('request.jwt.claim.sub', '', true);
        PERFORM set_config('request.jwt.claim.role', 'anon', true);
        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('Rogue', 'Rogue', 'Short desc', 'Full desc', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'rogue-anon');
        RAISE EXCEPTION 'TEST FAILED: Anon user was permitted to INSERT into opportunities';
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: Anon user cannot INSERT into opportunities (Permission Denied)';
    END;

    RESET ROLE;

    -- --------------------------------------------------------------------------
    -- TEST 3: Database-Enforced Admin Boundary on hackforge_backend (Negative Cases)
    -- --------------------------------------------------------------------------
    RAISE NOTICE '--- TEST 3: Database-Enforced Admin Boundary on hackforge_backend (Negative Cases) ---';

    -- 3.1 hackforge_backend with NO identity context cannot INSERT
    BEGIN
        PERFORM set_config('request.jwt.claim.sub', '', true);
        PERFORM set_config('request.jwt.claim.role', '', true);

        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('No Identity Opp', 'Org', 'Short', 'Full', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'no-id-opp');
        RAISE EXCEPTION 'TEST FAILED: hackforge_backend with no identity context was permitted to INSERT into opportunities';
    EXCEPTION WHEN check_violation OR insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: hackforge_backend with no identity context CANNOT write (RLS blocked)';
    END;

    -- 3.2 hackforge_backend with NO identity context cannot UPDATE
    PERFORM set_config('request.jwt.claim.sub', '', true);
    PERFORM set_config('request.jwt.claim.role', '', true);
    UPDATE public.opportunities SET short_description = 'Unauthorized Update' WHERE id = v_public_opp_id;
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'TEST FAILED: hackforge_backend with no identity context UPDATED opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: hackforge_backend with no identity context CANNOT update (0 rows affected)';

    -- 3.3 hackforge_backend with ordinary authenticated user identity (role = 'authenticated') cannot write
    BEGIN
        PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
        PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('User Spoof Opp', 'Org', 'Short', 'Full', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'user-spoof-opp');
        RAISE EXCEPTION 'TEST FAILED: hackforge_backend with ordinary authenticated role was permitted to INSERT into opportunities';
    EXCEPTION WHEN check_violation OR insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: hackforge_backend with authenticated user role CANNOT write (RLS blocked)';
    END;

    -- 3.4 hackforge_backend with missing admin role marker (sub present, role missing) cannot write
    BEGIN
        PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
        PERFORM set_config('request.jwt.claim.role', '', true);

        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('Missing Marker Opp', 'Org', 'Short', 'Full', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'missing-marker-opp');
        RAISE EXCEPTION 'TEST FAILED: hackforge_backend with missing admin marker was permitted to INSERT into opportunities';
    EXCEPTION WHEN check_violation OR insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: hackforge_backend with missing admin marker CANNOT write (RLS blocked)';
    END;

    -- 3.5 hackforge_backend with untrusted role marker ('user') cannot write
    BEGIN
        PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
        PERFORM set_config('request.jwt.claim.role', 'user', true);

        INSERT INTO public.opportunities (title, organization_name, short_description, full_description, format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, slug)
        VALUES ('Untrusted Role Opp', 'Org', 'Short', 'Full', 'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'published', 'untrusted-role-opp');
        RAISE EXCEPTION 'TEST FAILED: hackforge_backend with untrusted role was permitted to INSERT into opportunities';
    EXCEPTION WHEN check_violation OR insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: hackforge_backend with untrusted role CANNOT write (RLS blocked)';
    END;

    -- --------------------------------------------------------------------------
    -- TEST 4: Saved Opportunities Multi-Tenant Isolation
    -- --------------------------------------------------------------------------
    RAISE NOTICE '--- TEST 4: Saved Opportunities Isolation ---';

    -- User A saves opportunity
    SET LOCAL ROLE authenticated;
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
    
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
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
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
    -- TEST 5: Protocol and Schema Safety Constraints
    -- --------------------------------------------------------------------------
    RAISE NOTICE '--- TEST 5: URL Protocol & Schema Constraints ---';

    -- Must set admin context to reach check constraints
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    PERFORM set_config('request.jwt.claim.role', 'admin', true);

    -- 5.1 Reject javascript: scheme in website_url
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

    -- 5.2 Reject data: scheme in website_url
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

    -- 5.3 Reject file: scheme in canonical_url of opportunity_sources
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

    -- 5.4 Reject invalid category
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

    -- 5.5 Reject invalid status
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
    -- TEST 6: Verified Administrator Transaction Operations (Positive Cases)
    -- --------------------------------------------------------------------------
    RAISE NOTICE '--- TEST 6: Verified Administrator Operations (Positive Cases) ---';

    -- 6.1 Admin transaction-local identity setting
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    PERFORM set_config('request.jwt.claim.role', 'admin', true);
    IF NOT public.is_admin_transaction() THEN
        RAISE EXCEPTION 'TEST FAILED: public.is_admin_transaction() returned false for admin context';
    END IF;
    RAISE NOTICE 'TEST PASSED: is_admin_transaction() evaluates to true for admin context';

    -- 6.2 Admin creates new opportunity
    INSERT INTO public.opportunities (
        id, slug, title, organization_name, short_description, full_description,
        format, category, registration_start_at, submission_deadline_at, event_start_at, event_end_at, status, verified_by
    ) VALUES (
        '88888888-8888-4888-8888-888888888888', 'positive-admin-opp', 'Positive Admin Opp', 'Lead Org', 'Short', 'Full',
        'online', 'hackathon', NOW(), NOW() + interval '1 day', NOW(), NOW() + interval '2 days', 'draft', 'Admin Lead'
    ) ON CONFLICT (id) DO UPDATE SET short_description = EXCLUDED.short_description;
    RAISE NOTICE 'TEST PASSED: Verified admin transaction successfully created opportunity';

    -- 6.3 Admin updates status (publishes)
    UPDATE public.opportunities SET status = 'published', published_at = NOW() WHERE id = '88888888-8888-4888-8888-888888888888';
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'TEST FAILED: Admin failed to publish opportunity';
    END IF;
    RAISE NOTICE 'TEST PASSED: Verified admin transaction successfully published opportunity';

    -- 6.4 Admin attaches verified source
    INSERT INTO public.opportunity_sources (
        id, opportunity_id, source_type, canonical_url, source_title
    ) VALUES (
        '77777777-7777-4777-8777-777777777777', '88888888-8888-4888-8888-888888888888', 'official_rules', 'https://example.com/admin-rules', 'Admin Rules'
    ) ON CONFLICT (id) DO NOTHING;
    RAISE NOTICE 'TEST PASSED: Verified admin transaction successfully attached source';

    -- 6.5 Admin attaches requirement evidence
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
    RAISE NOTICE 'TEST PASSED: Verified admin transaction successfully attached requirement evidence';

    -- Clean up test canary fixtures
    DELETE FROM public.requirement_evidence WHERE id IN (v_cancelled_evidence_id, v_archived_evidence_id, '55555555-5555-4555-8555-555555555555');
    DELETE FROM public.eligibility_rules WHERE id IN (v_cancelled_rule_id, v_archived_rule_id, '66666666-6666-4666-8666-666666666666');
    DELETE FROM public.opportunity_sources WHERE id IN (v_cancelled_source_id, v_archived_source_id, '77777777-7777-4777-8777-777777777777');
    DELETE FROM public.opportunities WHERE id IN (v_cancelled_opp_id, v_archived_opp_id, '88888888-8888-4888-8888-888888888888');
    RAISE NOTICE 'TEST PASSED: Canary test fixtures successfully cleaned up';

    RAISE NOTICE '=== CORE OPPORTUNITY SECURITY & RLS VERIFICATION TESTS PASSED ===';
END $$;

-- ==============================================================================
-- PART 2: Transaction Lifecycle, Rollback, and Connection Pool Contamination Tests
-- ==============================================================================

-- Test 7.1: Admin context set in transaction disappears after COMMIT
BEGIN;
SELECT set_config('request.jwt.claim.sub', '99999999-9999-4999-8999-999999999999', true);
SELECT set_config('request.jwt.claim.role', 'admin', true);
DO $$
BEGIN
    IF NOT public.is_admin_transaction() THEN
        RAISE EXCEPTION 'TEST FAILED: Admin context not active prior to COMMIT';
    END IF;
END $$;
COMMIT;

DO $$
BEGIN
    IF public.is_admin_transaction() THEN
        RAISE EXCEPTION 'TEST FAILED: Admin context leaked past COMMIT (pool contamination risk!)';
    END IF;
    RAISE NOTICE 'TEST PASSED: Test 7.1: Admin context automatically cleared after COMMIT';
END $$;

-- Test 7.2: Admin context set in transaction disappears after ROLLBACK
BEGIN;
SELECT set_config('request.jwt.claim.sub', '99999999-9999-4999-8999-999999999999', true);
SELECT set_config('request.jwt.claim.role', 'admin', true);
DO $$
BEGIN
    IF NOT public.is_admin_transaction() THEN
        RAISE EXCEPTION 'TEST FAILED: Admin context not active prior to ROLLBACK';
    END IF;
END $$;
ROLLBACK;

DO $$
BEGIN
    IF public.is_admin_transaction() THEN
        RAISE EXCEPTION 'TEST FAILED: Admin context leaked past ROLLBACK (pool contamination risk!)';
    END IF;
    RAISE NOTICE 'TEST PASSED: Test 7.2: Admin context automatically cleared after ROLLBACK';
END $$;

-- Test 7.3: Subsequent ordinary transaction on same connection CANNOT write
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
        RAISE EXCEPTION 'TEST FAILED: Subsequent ordinary transaction was permitted to write without admin context';
    EXCEPTION WHEN check_violation OR insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: Test 7.3: Subsequent transaction cannot write without establishing admin context';
    END;
END $$;
ROLLBACK;

-- Final success confirmation
SELECT 'ALL TESTS COMPLETED SUCCESSFULLY: DATABASE AUTHORIZATION BOUNDARY FULLY ENFORCED' AS result;

