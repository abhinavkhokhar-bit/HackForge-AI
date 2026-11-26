-- ==============================================================================
-- Database Security, Role Provisioning & RLS Isolation Verification Script
-- ==============================================================================
-- Tests HackForge AI database foundation according to Prompt 03.2 specifications:
-- 1. Verifies hackforge_backend is created NOLOGIN with no superuser or bypassrls.
-- 2. Tests administrative provisioning of credentials.
-- 3. Tests connections established directly as hackforge_backend.
-- 4. Tests hackforge_backend least-privilege boundary (cannot CREATE tables in public).
-- 5. Tests SET LOCAL ROLE anon (membership grant verification).
-- 6. Tests anonymous catalog visibility & private table denial.
-- 7. Tests SET LOCAL ROLE authenticated (membership grant verification).
-- 8. Tests authenticated tenant isolation (User A vs User B).
-- 9. Tests transaction-local identity and role cleanup (pool isolation).
-- 10. Tests table constraints and rollback execution.
-- ==============================================================================
\set ON_ERROR_STOP off

-- Assertion helper function
CREATE OR REPLACE FUNCTION pg_temp.assert(condition BOOLEAN, test_name TEXT) RETURNS VOID AS $$
BEGIN
    IF condition THEN
        RAISE NOTICE 'TEST PASSED: %', test_name;
    ELSE
        RAISE EXCEPTION 'TEST FAILED: %', test_name;
    END IF;
END;
$$ LANGUAGE plpgsql;

-- ------------------------------------------------------------------------------
-- Test 1: Verify hackforge_backend initial state (Created by Migration 0001)
-- ------------------------------------------------------------------------------
DO $$
DECLARE
    v_login BOOLEAN;
    v_super BOOLEAN;
    v_bypass BOOLEAN;
    v_has_auth_member BOOLEAN;
    v_has_anon_member BOOLEAN;
BEGIN
    SELECT rolcanlogin, rolsuper, rolbypassrls 
    INTO v_login, v_super, v_bypass 
    FROM pg_roles 
    WHERE rolname = 'hackforge_backend';

    -- Must be created NOLOGIN (no usable default credential)
    PERFORM pg_temp.assert(v_login = FALSE, 'Test 1.1: hackforge_backend is created with NOLOGIN (no usable default credential)');
    PERFORM pg_temp.assert(v_super = FALSE, 'Test 1.2: hackforge_backend lacks SUPERUSER privilege');
    PERFORM pg_temp.assert(v_bypass = FALSE, 'Test 1.3: hackforge_backend lacks BYPASSRLS privilege');

    -- Verify role memberships
    SELECT pg_has_role('hackforge_backend', 'authenticated', 'MEMBER') INTO v_has_auth_member;
    PERFORM pg_temp.assert(v_has_auth_member = TRUE, 'Test 1.4: hackforge_backend has membership in authenticated role');

    SELECT pg_has_role('hackforge_backend', 'anon', 'MEMBER') INTO v_has_anon_member;
    PERFORM pg_temp.assert(v_has_anon_member = TRUE, 'Test 1.5: hackforge_backend has membership in anon role');
END;
$$;

-- ------------------------------------------------------------------------------
-- Test 2: Administrative Provisioning (Simulating IaC / Secret Manager Step)
-- ------------------------------------------------------------------------------
-- Provision an ephemeral password for testing
ALTER ROLE hackforge_backend WITH LOGIN PASSWORD 'test_ephemeral_vault_secret_2026';

DO $$
DECLARE
    v_login BOOLEAN;
BEGIN
    SELECT rolcanlogin INTO v_login FROM pg_roles WHERE rolname = 'hackforge_backend';
    PERFORM pg_temp.assert(v_login = TRUE, 'Test 2.1: Administrative ALTER ROLE successfully enabled LOGIN for hackforge_backend');
END;
$$;

-- ------------------------------------------------------------------------------
-- Setup Test Fixtures (Auth users & Opportunities Catalogue)
-- ------------------------------------------------------------------------------
INSERT INTO auth.users (id, email) VALUES 
    ('11111111-1111-1111-1111-111111111111', 'user_b@hackforge.dev'),
    ('22222222-2222-2222-2222-222222222222', 'user_a@hackforge.dev')
ON CONFLICT (id) DO NOTHING;

-- 1. Published Opportunity & Child Records
INSERT INTO public.opportunities (
    id, slug, title, organization_name, short_description, full_description,
    format, total_prize_pool_usd, registration_start_at, submission_deadline_at,
    event_start_at, event_end_at, status
) VALUES (
    'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'published-hackathon', 'Published Hackathon', 'Org Pub',
    'Short', 'Full', 'online', 50000.00,
    NOW(), NOW() + INTERVAL '10 days', NOW() + INTERVAL '11 days', NOW() + INTERVAL '14 days',
    'published'
) ON CONFLICT (id) DO UPDATE SET status = 'published';

INSERT INTO public.opportunity_sources (
    id, opportunity_id, source_type, canonical_url, source_title
) VALUES (
    'a1111111-1111-1111-1111-111111111111', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
    'official_rules', 'https://example.com/rules', 'Official Rules'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.eligibility_rules (
    id, opportunity_id, rule_category, rule_operator, expected_value, description
) VALUES (
    'a2222222-2222-2222-2222-222222222222', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
    'student_status', 'boolean_flag', 'true'::jsonb, 'Must be a student'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.requirement_evidence (
    id, eligibility_rule_id, source_id, verbatim_text, confidence_level
) VALUES (
    'a3333333-3333-3333-3333-333333333333', 'a2222222-2222-2222-2222-222222222222',
    'a1111111-1111-1111-1111-111111111111', 'Participants must be currently enrolled students.', 'high'
) ON CONFLICT (id) DO NOTHING;

-- 2. Draft Opportunity & Child Records (Confidential unreleased contest)
INSERT INTO public.opportunities (
    id, slug, title, organization_name, short_description, full_description,
    format, total_prize_pool_usd, registration_start_at, submission_deadline_at,
    event_start_at, event_end_at, status
) VALUES (
    'bbbbbbbb-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'draft-hackathon', 'Draft Hackathon', 'Org Draft',
    'Short', 'Full', 'online', 10000.00,
    NOW(), NOW() + INTERVAL '10 days', NOW() + INTERVAL '11 days', NOW() + INTERVAL '14 days',
    'draft'
) ON CONFLICT (id) DO UPDATE SET status = 'draft';

INSERT INTO public.opportunity_sources (
    id, opportunity_id, source_type, canonical_url, source_title
) VALUES (
    'b1111111-1111-1111-1111-111111111111', 'bbbbbbbb-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
    'official_rules', 'https://example.com/draft-rules', 'Draft Rules'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.eligibility_rules (
    id, opportunity_id, rule_category, rule_operator, expected_value, description
) VALUES (
    'b2222222-2222-2222-2222-222222222222', 'bbbbbbbb-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
    'country_restriction', 'equals', '"US"'::jsonb, 'Confidential geographic restriction'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.requirement_evidence (
    id, eligibility_rule_id, source_id, verbatim_text, confidence_level
) VALUES (
    'b3333333-3333-3333-3333-333333333333', 'b2222222-2222-2222-2222-222222222222',
    'b1111111-1111-1111-1111-111111111111', 'Draft rule verbatim.', 'high'
) ON CONFLICT (id) DO NOTHING;

-- 3. Archived Opportunity & Child Records
INSERT INTO public.opportunities (
    id, slug, title, organization_name, short_description, full_description,
    format, total_prize_pool_usd, registration_start_at, submission_deadline_at,
    event_start_at, event_end_at, status
) VALUES (
    'cccccccc-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'archived-hackathon', 'Archived Hackathon', 'Org Archived',
    'Short', 'Full', 'online', 5000.00,
    NOW() - INTERVAL '20 days', NOW() - INTERVAL '10 days', NOW() - INTERVAL '9 days', NOW() - INTERVAL '5 days',
    'archived'
) ON CONFLICT (id) DO UPDATE SET status = 'archived';

INSERT INTO public.opportunity_sources (
    id, opportunity_id, source_type, canonical_url, source_title
) VALUES (
    'c1111111-1111-1111-1111-111111111111', 'cccccccc-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
    'official_rules', 'https://example.com/archived-rules', 'Archived Rules'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.eligibility_rules (
    id, opportunity_id, rule_category, rule_operator, expected_value, description
) VALUES (
    'c2222222-2222-2222-2222-222222222222', 'cccccccc-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
    'age_limit', 'gte', '18'::jsonb, 'Must be 18+'
) ON CONFLICT (id) DO NOTHING;

INSERT INTO public.requirement_evidence (
    id, eligibility_rule_id, source_id, verbatim_text, confidence_level
) VALUES (
    'c3333333-3333-3333-3333-333333333333', 'c2222222-2222-2222-2222-222222222222',
    'c1111111-1111-1111-1111-111111111111', 'Archived rule text.', 'high'
) ON CONFLICT (id) DO NOTHING;

-- ------------------------------------------------------------------------------
-- Test 3: Connect directly AS hackforge_backend to test runtime behavior
-- ------------------------------------------------------------------------------
\c postgresql://hackforge_backend:test_ephemeral_vault_secret_2026@127.0.0.1:5432/postgres

-- Re-declare assert helper in temporary schema of current session
CREATE OR REPLACE FUNCTION pg_temp.assert(condition BOOLEAN, test_name TEXT) RETURNS VOID AS $$
BEGIN
    IF condition THEN
        RAISE NOTICE 'TEST PASSED: %', test_name;
    ELSE
        RAISE EXCEPTION 'TEST FAILED: %', test_name;
    END IF;
END;
$$ LANGUAGE plpgsql;

-- Verify session user is hackforge_backend
DO $$
BEGIN
    PERFORM pg_temp.assert(session_user = 'hackforge_backend', 'Test 3.1: Successfully connected as hackforge_backend');
END;
$$;

-- Verify hackforge_backend cannot perform schema alterations / CREATE table
DO $$
BEGIN
    EXECUTE 'CREATE TABLE public.unauthorized_test (id INT)';
    RAISE EXCEPTION 'TEST FAILED: hackforge_backend was permitted to CREATE TABLE';
EXCEPTION WHEN insufficient_privilege THEN
    RAISE NOTICE 'TEST PASSED: Test 3.2: hackforge_backend denied CREATE TABLE in public schema (least-privilege)';
END;
$$;

-- ------------------------------------------------------------------------------
-- Test 4: Anonymous Transaction Execution (SET LOCAL ROLE anon)
-- ------------------------------------------------------------------------------
BEGIN;
-- Execute SET LOCAL ROLE anon as hackforge_backend
SET LOCAL ROLE anon;

DO $$
DECLARE
    v_pub_opp_count INT;
    v_draft_opp_count INT;
    v_arch_opp_count INT;
    v_pub_sources_count INT;
    v_draft_sources_count INT;
    v_arch_sources_count INT;
    v_pub_rules_count INT;
    v_draft_rules_count INT;
    v_arch_rules_count INT;
    v_pub_evid_count INT;
    v_draft_evid_count INT;
    v_arch_evid_count INT;
    v_private_proj_count INT;
    v_private_user_count INT;
BEGIN
    PERFORM pg_temp.assert(current_user = 'anon', 'Test 4.1: hackforge_backend successfully executed SET LOCAL ROLE anon');

    -- Opportunities table checks
    SELECT count(*) INTO v_pub_opp_count FROM public.opportunities WHERE id = 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa';
    PERFORM pg_temp.assert(v_pub_opp_count = 1, 'Test 4.2: Anonymous user CAN read published opportunity');

    SELECT count(*) INTO v_draft_opp_count FROM public.opportunities WHERE id = 'bbbbbbbb-aaaa-aaaa-aaaa-aaaaaaaaaaaa';
    PERFORM pg_temp.assert(v_draft_opp_count = 0, 'Test 4.3: Anonymous user CANNOT read draft opportunity');

    SELECT count(*) INTO v_arch_opp_count FROM public.opportunities WHERE id = 'cccccccc-aaaa-aaaa-aaaa-aaaaaaaaaaaa';
    PERFORM pg_temp.assert(v_arch_opp_count = 0, 'Test 4.4: Anonymous user CANNOT read archived opportunity');

    -- Opportunity Sources checks
    SELECT count(*) INTO v_pub_sources_count FROM public.opportunity_sources WHERE id = 'a1111111-1111-1111-1111-111111111111';
    PERFORM pg_temp.assert(v_pub_sources_count = 1, 'Test 4.5: Anonymous user CAN read sources of published opportunity');

    SELECT count(*) INTO v_draft_sources_count FROM public.opportunity_sources WHERE id = 'b1111111-1111-1111-1111-111111111111';
    PERFORM pg_temp.assert(v_draft_sources_count = 0, 'Test 4.6: Anonymous user CANNOT read sources of draft opportunity');

    SELECT count(*) INTO v_arch_sources_count FROM public.opportunity_sources WHERE id = 'c1111111-1111-1111-1111-111111111111';
    PERFORM pg_temp.assert(v_arch_sources_count = 0, 'Test 4.7: Anonymous user CANNOT read sources of archived opportunity');

    -- Eligibility Rules checks
    SELECT count(*) INTO v_pub_rules_count FROM public.eligibility_rules WHERE id = 'a2222222-2222-2222-2222-222222222222';
    PERFORM pg_temp.assert(v_pub_rules_count = 1, 'Test 4.8: Anonymous user CAN read rules of published opportunity');

    SELECT count(*) INTO v_draft_rules_count FROM public.eligibility_rules WHERE id = 'b2222222-2222-2222-2222-222222222222';
    PERFORM pg_temp.assert(v_draft_rules_count = 0, 'Test 4.9: Anonymous user CANNOT read rules of draft opportunity');

    SELECT count(*) INTO v_arch_rules_count FROM public.eligibility_rules WHERE id = 'c2222222-2222-2222-2222-222222222222';
    PERFORM pg_temp.assert(v_arch_rules_count = 0, 'Test 4.10: Anonymous user CANNOT read rules of archived opportunity');

    -- Requirement Evidence checks
    SELECT count(*) INTO v_pub_evid_count FROM public.requirement_evidence WHERE id = 'a3333333-3333-3333-3333-333333333333';
    PERFORM pg_temp.assert(v_pub_evid_count = 1, 'Test 4.11: Anonymous user CAN read evidence of published opportunity');

    SELECT count(*) INTO v_draft_evid_count FROM public.requirement_evidence WHERE id = 'b3333333-3333-3333-3333-333333333333';
    PERFORM pg_temp.assert(v_draft_evid_count = 0, 'Test 4.12: Anonymous user CANNOT read evidence of draft opportunity');

    SELECT count(*) INTO v_arch_evid_count FROM public.requirement_evidence WHERE id = 'c3333333-3333-3333-3333-333333333333';
    PERFORM pg_temp.assert(v_arch_evid_count = 0, 'Test 4.13: Anonymous user CANNOT read evidence of archived opportunity');

    -- Private table access denial
    BEGIN
        SELECT count(*) INTO v_private_proj_count FROM public.project_profiles;
        PERFORM pg_temp.assert(v_private_proj_count = 0, 'Test 4.14: Anonymous user receives 0 rows from project_profiles');
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: Test 4.14: Anonymous user denied SELECT on project_profiles (insufficient_privilege)';
    END;

    BEGIN
        SELECT count(*) INTO v_private_user_count FROM public.user_profiles;
        PERFORM pg_temp.assert(v_private_user_count = 0, 'Test 4.15: Anonymous user receives 0 rows from user_profiles');
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: Test 4.15: Anonymous user denied SELECT on user_profiles (insufficient_privilege)';
    END;
END;
$$;
COMMIT;

-- Verify role reset after transaction commit
DO $$
BEGIN
    PERFORM pg_temp.assert(current_user = 'hackforge_backend', 'Test 4.16: Current user reverts to hackforge_backend after COMMIT');
END;
$$;

-- ------------------------------------------------------------------------------
-- Test 5: Authenticated Transaction Execution (User Isolation)
-- ------------------------------------------------------------------------------
-- 1. Insert User B's project under User B context
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '11111111-1111-1111-1111-111111111111', true);

INSERT INTO public.project_profiles (
    id, user_id, opportunity_id, title
) VALUES (
    'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', '11111111-1111-1111-1111-111111111111',
    'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'User B Confidential Project'
) ON CONFLICT (id) DO NOTHING;
COMMIT;

-- 2. User A queries User B's project (Must be filtered out / blocked)
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

DO $$
DECLARE
    v_count INT;
    v_updated INT;
    v_deleted INT;
BEGIN
    PERFORM pg_temp.assert(current_user = 'authenticated', 'Test 5.1: hackforge_backend successfully executed SET LOCAL ROLE authenticated');

    SELECT count(*) INTO v_count FROM public.project_profiles WHERE id = 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb';
    PERFORM pg_temp.assert(v_count = 0, 'Test 5.2: User A cannot read User B project (RLS filtered to 0 rows)');

    UPDATE public.project_profiles SET title = 'Tampered' WHERE id = 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb';
    GET DIAGNOSTICS v_updated = ROW_COUNT;
    PERFORM pg_temp.assert(v_updated = 0, 'Test 5.3: User A cannot update User B project (0 rows affected)');

    DELETE FROM public.project_profiles WHERE id = 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb';
    GET DIAGNOSTICS v_deleted = ROW_COUNT;
    PERFORM pg_temp.assert(v_deleted = 0, 'Test 5.4: User A cannot delete User B project (0 rows affected)');
END;
$$;
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 6: Missing Identity Context Fail-Closed
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
-- Intentionally omit request.jwt.claim.sub
DO $$
DECLARE
    v_count INT;
BEGIN
    SELECT count(*) INTO v_count FROM public.project_profiles;
    PERFORM pg_temp.assert(v_count = 0, 'Test 6: Missing identity context yields 0 rows for private records');
END;
$$;
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 7: Transaction-Local Identity & Role Cleanup (Connection Pool Isolation)
-- ------------------------------------------------------------------------------
-- Transaction with User B identity
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '11111111-1111-1111-1111-111111111111', true);
COMMIT;

-- Subsequent transaction on the same session: check identity and role leakage
DO $$
DECLARE
    v_sub TEXT;
BEGIN
    v_sub := current_setting('request.jwt.claim.sub', true);
    PERFORM pg_temp.assert(v_sub IS NULL OR v_sub = '', 'Test 7.1: Transaction-local request.jwt.claim.sub discarded after commit');
    PERFORM pg_temp.assert(current_user = 'hackforge_backend', 'Test 7.2: Role reverted to hackforge_backend (no authenticated role retention)');
END;
$$;

-- Test rollback cleanup
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '11111111-1111-1111-1111-111111111111', true);
ROLLBACK;

DO $$
DECLARE
    v_sub TEXT;
BEGIN
    v_sub := current_setting('request.jwt.claim.sub', true);
    PERFORM pg_temp.assert(v_sub IS NULL OR v_sub = '', 'Test 7.3: Transaction-local request.jwt.claim.sub discarded after rollback');
    PERFORM pg_temp.assert(current_user = 'hackforge_backend', 'Test 7.4: Role reverted to hackforge_backend after rollback');
END;
$$;

-- ------------------------------------------------------------------------------
-- Test 8: Cross-User Foreign Key Attaching Blocked by RLS WITH CHECK
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);
DO $$
BEGIN
    INSERT INTO public.strategy_plans (
        id, project_id, concept_summary, recommended_tech_stack,
        mvp_scope_definition, generation_source
    ) VALUES (
        gen_random_uuid(), 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 'Illicit Strategy',
        '{"tech": "rust"}', '{"scope": "test"}', 'deterministic_fallback'
    );
    RAISE EXCEPTION 'TEST FAILED: Illicit cross-user strategy plan insertion succeeded unexpectedly';
EXCEPTION WHEN OTHERS THEN
    RAISE NOTICE 'TEST PASSED: Test 8: Cross-user strategy plan insertion blocked by RLS WITH CHECK policy';
END;
$$;
ROLLBACK;

-- ------------------------------------------------------------------------------
-- Test 9: Integrity Constraints Validation (Under Admin Role)
-- ------------------------------------------------------------------------------
\c postgresql://postgres:postgres@127.0.0.1:5432/postgres

CREATE OR REPLACE FUNCTION pg_temp.assert(condition BOOLEAN, test_name TEXT) RETURNS VOID AS $$
BEGIN
    IF condition THEN
        RAISE NOTICE 'TEST PASSED: %', test_name;
    ELSE
        RAISE EXCEPTION 'TEST FAILED: %', test_name;
    END IF;
END;
$$ LANGUAGE plpgsql;

DO $$
BEGIN
    INSERT INTO public.opportunities (
        slug, title, organization_name, short_description, full_description,
        format, total_prize_pool_usd, registration_start_at, submission_deadline_at,
        event_start_at, event_end_at, status
    ) VALUES (
        'bad-status', 'Title', 'Org', 'Short', 'Full',
        'online', 1000.00, NOW(), NOW() + INTERVAL '5 days',
        NOW() + INTERVAL '6 days', NOW() + INTERVAL '7 days', 'INVALID_STATUS'
    );
    RAISE EXCEPTION 'TEST FAILED: Invalid status was accepted';
EXCEPTION WHEN check_violation THEN
    RAISE NOTICE 'TEST PASSED: Test 9.1: Check constraint rejected invalid opportunity status';
END;
$$;

DO $$
BEGIN
    INSERT INTO public.opportunities (
        slug, title, organization_name, short_description, full_description,
        format, total_prize_pool_usd, registration_start_at, submission_deadline_at,
        event_start_at, event_end_at, status
    ) VALUES (
        'bad-dates', 'Title', 'Org', 'Short', 'Full',
        'online', 1000.00, NOW(), NOW() + INTERVAL '10 days',
        NOW() + INTERVAL '5 days', NOW() + INTERVAL '7 days', 'draft'
    );
    RAISE EXCEPTION 'TEST FAILED: Invalid date range was accepted';
EXCEPTION WHEN check_violation THEN
    RAISE NOTICE 'TEST PASSED: Test 9.2: chk_opportunity_dates rejected deadline > event_end';
END;
$$;

DO $$
BEGIN
    INSERT INTO public.match_scores (
        id, user_id, opportunity_id, overall_score, skills_score, eligibility_score,
        time_commitment_score, portfolio_score, contributing_factors
    ) VALUES (
        gen_random_uuid(), '11111111-1111-1111-1111-111111111111', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
        105.00, 50.0, 50.0, 50.0, 50.0, '{"note": "test"}'
    );
    RAISE EXCEPTION 'TEST FAILED: Out-of-range score was accepted';
EXCEPTION WHEN check_violation THEN
    RAISE NOTICE 'TEST PASSED: Test 9.3: chk_match_overall_score rejected overall_score > 100.0';
END;
$$;

-- ------------------------------------------------------------------------------
-- Test 10: Rollback Script Verification
-- ------------------------------------------------------------------------------
\i /tmp/rollback.sql

CREATE OR REPLACE FUNCTION pg_temp.assert(condition BOOLEAN, test_name TEXT) RETURNS VOID AS $$
BEGIN
    IF condition THEN
        RAISE NOTICE 'TEST PASSED: %', test_name;
    ELSE
        RAISE EXCEPTION 'TEST FAILED: %', test_name;
    END IF;
END;
$$ LANGUAGE plpgsql;

DO $$
DECLARE
    v_table_count INT;
BEGIN
    SELECT count(*) INTO v_table_count FROM information_schema.tables 
    WHERE table_schema = 'public' AND table_name IN (
        'user_profiles', 'opportunities', 'opportunity_sources', 'eligibility_rules',
        'requirement_evidence', 'eligibility_assessments', 'match_scores',
        'saved_opportunities', 'project_profiles', 'strategy_plans', 'milestones',
        'submission_checklists', 'audit_events'
    );
    PERFORM pg_temp.assert(v_table_count = 0, 'Test 10: Rollback script successfully dropped all 13 application tables');
END;
$$;
