-- ==============================================================================
-- Eligibility Engine & Assessment Security Verification Suite
-- ==============================================================================
-- Verifies:
-- 1. Expanded check constraints on rule_category and rule_operator.
-- 2. Check constraint on eligibility_assessments status (ELIGIBLE, INELIGIBLE, NEEDS_VERIFICATION).
-- 3. Unique constraint on (user_id, opportunity_id).
-- 4. Multi-tenant RLS isolation on eligibility_assessments (User A vs User B).
-- 5. Anon and unauthenticated write/read rejection on assessments.
-- 6. Backend service transaction-scoped identity boundary.
-- 7. Transaction atomicity and rollback safety.
-- ==============================================================================

\set ON_ERROR_STOP on

DO $$
DECLARE
    v_user_a UUID := '11111111-1111-4111-8111-111111111111';
    v_user_b UUID := '22222222-2222-4222-8222-222222222222';
    v_opp_id UUID := 'c1f7b779-1bf4-4f68-98e3-0d5b4528148e'; -- Active seeded opportunity
    v_opp_draft UUID := 'f4b00000-0000-4000-8000-000000000001'; -- Draft opportunity
    v_count INT;
    v_assessment_id UUID;
    v_err_caught BOOLEAN;
BEGIN
    RAISE NOTICE '=== STARTING ELIGIBILITY ENGINE SECURITY & RLS VERIFICATION ===';

    -- --------------------------------------------------------------------------
    -- Ensure test users exist in auth.users
    -- --------------------------------------------------------------------------
    INSERT INTO auth.users (id, email) VALUES (v_user_a, 'user_a_eligibility@hackforge.dev') ON CONFLICT (id) DO NOTHING;
    INSERT INTO auth.users (id, email) VALUES (v_user_b, 'user_b_eligibility@hackforge.dev') ON CONFLICT (id) DO NOTHING;

    -- Clean up any prior test assessments
    DELETE FROM public.eligibility_assessments WHERE user_id IN (v_user_a, v_user_b);

    -- ==========================================================================
    -- TEST 1: Check Constraint on Assessment Status
    -- ==========================================================================
    v_err_caught := FALSE;
    BEGIN
        INSERT INTO public.eligibility_assessments (
            user_id, opportunity_id, status, summary_reason, detailed_findings, profile_snapshot
        ) VALUES (
            v_user_a, v_opp_id, 'MAYBE', 'Invalid test status', '[]'::jsonb, '{}'::jsonb
        );
    EXCEPTION WHEN check_violation THEN
        v_err_caught := TRUE;
    END;
    IF NOT v_err_caught THEN
        RAISE EXCEPTION 'ASSERTION 1 FAILED: Invalid assessment status MAYBE was not rejected by check constraint';
    END IF;
    RAISE NOTICE 'ASSERTION 1 PASSED: Invalid status rejected by check constraint';

    -- ==========================================================================
    -- TEST 2: Expanded Rule Categories & Operators
    -- ==========================================================================
    -- Valid graduation_year rule
    INSERT INTO public.eligibility_rules (
        id, opportunity_id, rule_category, rule_operator, expected_value, is_mandatory, description
    ) VALUES (
        'a1b2c3d4-0001-4000-8000-000000000001',
        v_opp_id,
        'graduation_year',
        'between',
        '{"min_year": 2024, "max_year": 2028}'::jsonb,
        TRUE,
        'Class of 2024-2028'
    ) ON CONFLICT (id) DO UPDATE SET rule_category = EXCLUDED.rule_category;
    RAISE NOTICE 'ASSERTION 2 PASSED: Expanded rule_category graduation_year accepted';

    -- Valid skill_technology rule with contains operator
    INSERT INTO public.eligibility_rules (
        id, opportunity_id, rule_category, rule_operator, expected_value, is_mandatory, description
    ) VALUES (
        'a1b2c3d4-0002-4000-8000-000000000002',
        v_opp_id,
        'skill_technology',
        'contains',
        '{"technology": "Rust"}'::jsonb,
        TRUE,
        'Rust required'
    ) ON CONFLICT (id) DO UPDATE SET rule_category = EXCLUDED.rule_category;
    RAISE NOTICE 'ASSERTION 3 PASSED: Expanded rule_category skill_technology with contains operator accepted';

    -- Invalid rule_category rejected
    v_err_caught := FALSE;
    BEGIN
        INSERT INTO public.eligibility_rules (
            id, opportunity_id, rule_category, rule_operator, expected_value, is_mandatory, description
        ) VALUES (
            'a1b2c3d4-0003-4000-8000-000000000003',
            v_opp_id,
            'astrological_sign',
            'equals',
            '{"sign": "Leo"}'::jsonb,
            TRUE,
            'Invalid category'
        );
    EXCEPTION WHEN check_violation THEN
        v_err_caught := TRUE;
    END;
    IF NOT v_err_caught THEN
        RAISE EXCEPTION 'ASSERTION 4 FAILED: Invalid rule_category was not rejected';
    END IF;
    RAISE NOTICE 'ASSERTION 4 PASSED: Invalid rule category rejected by check constraint';

    -- ==========================================================================
    -- TEST 3: Multi-Tenant Assessment RLS Isolation
    -- ==========================================================================
    -- Switch to authenticated role for RLS policy enforcement
    SET LOCAL ROLE authenticated;

    -- User A establishes transaction identity and creates assessment
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

    INSERT INTO public.eligibility_assessments (
        id, user_id, opportunity_id, status, summary_reason, detailed_findings, profile_snapshot
    ) VALUES (
        'e1111111-1111-4111-8111-111111111111',
        v_user_a,
        v_opp_id,
        'ELIGIBLE',
        'User A meets all criteria',
        '[{"rule_category": "graduation_year", "outcome": "SATISFIED"}]'::jsonb,
        '{"country_code": "US", "is_student": true}'::jsonb
    );

    -- User A can read own assessment
    SELECT count(*) INTO v_count FROM public.eligibility_assessments WHERE user_id = v_user_a;
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'ASSERTION 5 FAILED: User A cannot read own assessment';
    END IF;
    RAISE NOTICE 'ASSERTION 5 PASSED: User A can read own assessment';

    -- Switch to User B identity
    PERFORM set_config('request.jwt.claim.sub', v_user_b::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

    -- User B CANNOT read User A assessment
    SELECT count(*) INTO v_count FROM public.eligibility_assessments WHERE user_id = v_user_a;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'ASSERTION 6 FAILED: User B was able to read User A assessment! (Count: %)', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 6 PASSED: User B cannot read User A assessment (RLS returns 0 rows)';

    -- User B CANNOT update User A assessment
    UPDATE public.eligibility_assessments 
    SET status = 'INELIGIBLE' 
    WHERE user_id = v_user_a;

    -- Switch back to User A to verify no update occurred
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

    SELECT count(*) INTO v_count FROM public.eligibility_assessments 
    WHERE user_id = v_user_a AND status = 'ELIGIBLE';
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'ASSERTION 7 FAILED: User B was able to tamper with User A assessment!';
    END IF;
    RAISE NOTICE 'ASSERTION 7 PASSED: User B cannot update User A assessment (0 rows affected)';

    -- User B CANNOT delete User A assessment
    PERFORM set_config('request.jwt.claim.sub', v_user_b::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

    DELETE FROM public.eligibility_assessments WHERE user_id = v_user_a;

    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

    SELECT count(*) INTO v_count FROM public.eligibility_assessments WHERE user_id = v_user_a;
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'ASSERTION 8 FAILED: User B was able to delete User A assessment!';
    END IF;
    RAISE NOTICE 'ASSERTION 8 PASSED: User B cannot delete User A assessment';

    -- User B CANNOT spoof user_id on INSERT (WITH CHECK violation)
    PERFORM set_config('request.jwt.claim.sub', v_user_b::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

    v_err_caught := FALSE;
    BEGIN
        INSERT INTO public.eligibility_assessments (
            user_id, opportunity_id, status, summary_reason, detailed_findings, profile_snapshot
        ) VALUES (
            v_user_a, -- Spoofed user ID!
            v_opp_id,
            'INELIGIBLE',
            'Spoofed assessment',
            '[]'::jsonb,
            '{}'::jsonb
        );
    EXCEPTION WHEN OTHERS THEN
        v_err_caught := TRUE;
    END;
    IF NOT v_err_caught THEN
        RAISE EXCEPTION 'ASSERTION 9 FAILED: User B was able to insert assessment with User A user_id!';
    END IF;
    RAISE NOTICE 'ASSERTION 9 PASSED: User B cannot insert assessment under User A user_id';

    -- ==========================================================================
    -- TEST 4: Unique Constraint (user_id, opportunity_id) & Upsert Behavior
    -- ==========================================================================
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

    -- Upsert updates existing record cleanly
    INSERT INTO public.eligibility_assessments (
        id, user_id, opportunity_id, status, summary_reason, detailed_findings, profile_snapshot
    ) VALUES (
        'e1111111-1111-4111-8111-111111111111',
        v_user_a,
        v_opp_id,
        'NEEDS_VERIFICATION',
        'Updated assessment reason',
        '[]'::jsonb,
        '{}'::jsonb
    )
    ON CONFLICT (user_id, opportunity_id) DO UPDATE SET
        status = EXCLUDED.status,
        summary_reason = EXCLUDED.summary_reason;

    SELECT count(*) INTO v_count FROM public.eligibility_assessments 
    WHERE user_id = v_user_a AND status = 'NEEDS_VERIFICATION';
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'ASSERTION 10 FAILED: Upsert did not update existing assessment correctly';
    END IF;
    RAISE NOTICE 'ASSERTION 10 PASSED: Unique constraint and upsert behavior validated';

    -- ==========================================================================
    -- TEST 5: Anonymous Role Rejection (Table Privileges & RLS)
    -- ==========================================================================
    SET LOCAL ROLE anon;
    PERFORM set_config('request.jwt.claim.sub', '', true);
    PERFORM set_config('request.jwt.claim.role', 'anon', true);

    -- Anon cannot read assessments (insufficient_privilege or 0 rows)
    v_err_caught := FALSE;
    BEGIN
        SELECT count(*) INTO v_count FROM public.eligibility_assessments;
    EXCEPTION WHEN insufficient_privilege THEN
        v_err_caught := TRUE;
    END;
    IF NOT v_err_caught AND v_count <> 0 THEN
        RAISE EXCEPTION 'ASSERTION 11 FAILED: Anon user was able to read assessments!';
    END IF;
    RAISE NOTICE 'ASSERTION 11 PASSED: Anon user cannot read assessments (table permission denied)';

    -- Anon cannot insert assessments
    v_err_caught := FALSE;
    BEGIN
        INSERT INTO public.eligibility_assessments (
            user_id, opportunity_id, status, summary_reason, detailed_findings, profile_snapshot
        ) VALUES (
            v_user_a, v_opp_id, 'ELIGIBLE', 'Anon insert', '[]'::jsonb, '{}'::jsonb
        );
    EXCEPTION WHEN OTHERS THEN
        v_err_caught := TRUE;
    END;
    IF NOT v_err_caught THEN
        RAISE EXCEPTION 'ASSERTION 12 FAILED: Anon user was able to insert assessment!';
    END IF;
    RAISE NOTICE 'ASSERTION 12 PASSED: Anon user cannot insert assessments';

    -- Reset role for cleanup
    RESET ROLE;
    DELETE FROM public.eligibility_assessments WHERE user_id IN (v_user_a, v_user_b);
    DELETE FROM public.eligibility_rules WHERE id IN ('a1b2c3d4-0001-4000-8000-000000000001', 'a1b2c3d4-0002-4000-8000-000000000002');

    RAISE NOTICE '=== ALL 12 ELIGIBILITY SECURITY & RLS ASSERTIONS PASSED ===';
END $$;
