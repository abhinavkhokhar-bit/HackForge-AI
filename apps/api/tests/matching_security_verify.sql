-- ------------------------------------------------------------------------------
-- Test Script: matching_security_verify.sql
-- Description: Rigorous PostgreSQL 16 verification for match_scores schema,
--              check constraints, and Row-Level Security (RLS) multi-tenant isolation.
-- ------------------------------------------------------------------------------

DO $$
DECLARE
    v_user_a UUID := '11111111-1111-4111-8111-111111111111';
    v_user_b UUID := '22222222-2222-4222-8222-222222222222';
    v_admin_id UUID := '99999999-9999-4999-8999-999999999999';
    v_opp_id UUID := 'c1f7b779-1bf4-4f68-98e3-0d5b4528148e';
    v_opp_b UUID := 'd2e8c880-2cf5-4f79-a9f4-1e6c5639259f';
    v_count INT;
    v_score_id UUID := gen_random_uuid();
BEGIN
    RAISE NOTICE '=== STARTING MATCHING ENGINE SECURITY & RLS VERIFICATION ===';

    -- Ensure test users exist in auth.users
    INSERT INTO auth.users (id, email) VALUES 
        (v_user_a, 'user_a_match@hackforge.dev'),
        (v_user_b, 'user_b_match@hackforge.dev'),
        (v_admin_id, 'admin_match@hackforge.dev')
    ON CONFLICT (id) DO NOTHING;

    -- Clean existing test match scores
    DELETE FROM public.match_scores WHERE user_id IN (v_user_a, v_user_b);

    -- -------------------------------------------------------------------------
    -- 1. Check Constraint Verification
    -- -------------------------------------------------------------------------

    -- 1.1 Invalid coverage_percentage (< 0 or > 100) must fail
    BEGIN
        INSERT INTO public.match_scores (
            user_id, opportunity_id, overall_score, skills_score, eligibility_score,
            time_commitment_score, portfolio_score, contributing_factors, coverage_percentage,
            confidence_level, eligibility_status
        ) VALUES (
            v_user_a, v_opp_id, 80.0, 80.0, 100.0, 80.0, 80.0, '{}'::jsonb, 105.0, 'HIGH', 'ELIGIBLE'
        );
        RAISE EXCEPTION 'CHECK CONSTRAINT VIOLATION FAILED: Invalid coverage_percentage was accepted!';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'ASSERTION 1 PASSED: Invalid coverage_percentage (> 100) rejected by check constraint';
    END;

    -- 1.2 Invalid confidence_level must fail
    BEGIN
        INSERT INTO public.match_scores (
            user_id, opportunity_id, overall_score, skills_score, eligibility_score,
            time_commitment_score, portfolio_score, contributing_factors, coverage_percentage,
            confidence_level, eligibility_status
        ) VALUES (
            v_user_a, v_opp_id, 80.0, 80.0, 100.0, 80.0, 80.0, '{}'::jsonb, 85.0, 'SUPER_HIGH', 'ELIGIBLE'
        );
        RAISE EXCEPTION 'CHECK CONSTRAINT VIOLATION FAILED: Invalid confidence_level was accepted!';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'ASSERTION 2 PASSED: Invalid confidence_level rejected by check constraint';
    END;

    -- 1.3 Invalid eligibility_status must fail
    BEGIN
        INSERT INTO public.match_scores (
            user_id, opportunity_id, overall_score, skills_score, eligibility_score,
            time_commitment_score, portfolio_score, contributing_factors, coverage_percentage,
            confidence_level, eligibility_status
        ) VALUES (
            v_user_a, v_opp_id, 80.0, 80.0, 100.0, 80.0, 80.0, '{}'::jsonb, 85.0, 'HIGH', 'MAYBE_ELIGIBLE'
        );
        RAISE EXCEPTION 'CHECK CONSTRAINT VIOLATION FAILED: Invalid eligibility_status was accepted!';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'ASSERTION 3 PASSED: Invalid eligibility_status rejected by check constraint';
    END;

    -- -------------------------------------------------------------------------
    -- 2. Insert Base Records for User A and User B & Verify is_actionable Default
    -- -------------------------------------------------------------------------
    -- 2.1 Default is_actionable must be FALSE
    INSERT INTO public.match_scores (
        id, user_id, opportunity_id, overall_score, skills_score, eligibility_score,
        time_commitment_score, portfolio_score, contributing_factors, coverage_percentage,
        confidence_level, eligibility_status, action_recommendation
    ) VALUES (
        v_score_id, v_user_a, v_opp_id, 88.0, 90.0, 100.0, 85.0, 80.0,
        '{"factor_breakdowns": []}'::jsonb, 90.0, 'HIGH', 'ELIGIBLE', 'Great match'
    );

    DECLARE
        v_actionable_default BOOLEAN;
    BEGIN
        SELECT is_actionable INTO v_actionable_default FROM public.match_scores WHERE id = v_score_id;
        IF v_actionable_default IS NOT FALSE THEN
            RAISE EXCEPTION 'DEFAULT VIOLATION: is_actionable must default to FALSE, got %', v_actionable_default;
        END IF;
        RAISE NOTICE 'ASSERTION 4 PASSED: is_actionable defaults to FALSE on unexplicit insert';
    END;

    -- 2.2 Explicitly update is_actionable and test upsert
    UPDATE public.match_scores SET is_actionable = TRUE WHERE id = v_score_id;

    INSERT INTO public.match_scores (
        user_id, opportunity_id, overall_score, skills_score, eligibility_score,
        time_commitment_score, portfolio_score, contributing_factors, coverage_percentage,
        confidence_level, eligibility_status, is_actionable, action_recommendation
    ) VALUES (
        v_user_a, v_opp_id, 92.0, 95.0, 100.0, 90.0, 85.0,
        '{"factor_breakdowns": []}'::jsonb, 100.0, 'HIGH', 'ELIGIBLE', TRUE, 'Updated score'
    )
    ON CONFLICT (user_id, opportunity_id) DO UPDATE SET
        overall_score = EXCLUDED.overall_score;

    SELECT overall_score INTO v_count FROM public.match_scores WHERE id = v_score_id;
    IF v_count <> 92 THEN
        RAISE EXCEPTION 'UPSERT FAILED: Expected overall_score 92, got %', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 5 PASSED: Unique constraint and upsert behavior validated';

    -- -------------------------------------------------------------------------
    -- 3. Row-Level Security: Authenticated User Isolation
    -- -------------------------------------------------------------------------

    -- 3.1 User A can read own match score
    SET LOCAL ROLE authenticated;
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

    SELECT COUNT(*) INTO v_count FROM public.match_scores WHERE user_id = v_user_a;
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'RLS FAILED: User A cannot read own match score (count = %)', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 6 PASSED: User A can read own match score';

    -- 3.2 User B cannot read User A's match score
    PERFORM set_config('request.jwt.claim.sub', v_user_b::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
    SELECT COUNT(*) INTO v_count FROM public.match_scores WHERE user_id = v_user_a;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'RLS VIOLATION: User B can read User A match score! (count = %)', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 7 PASSED: User B cannot read User A match score (RLS returns 0 rows)';

    -- 3.3 User B cannot update User A's match score
    UPDATE public.match_scores SET overall_score = 10.0 WHERE user_id = v_user_a;
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'RLS VIOLATION: User B updated User A match score!';
    END IF;
    RAISE NOTICE 'ASSERTION 8 PASSED: User B cannot update User A match score (0 rows affected)';

    -- 3.4 User B cannot delete User A's match score
    DELETE FROM public.match_scores WHERE user_id = v_user_a;
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'RLS VIOLATION: User B deleted User A match score!';
    END IF;
    RAISE NOTICE 'ASSERTION 9 PASSED: User B cannot delete User A match score';

    -- 3.5 User B cannot insert match score under User A's user_id
    BEGIN
        INSERT INTO public.match_scores (
            user_id, opportunity_id, overall_score, skills_score, eligibility_score,
            time_commitment_score, portfolio_score, contributing_factors, coverage_percentage,
            confidence_level, eligibility_status
        ) VALUES (
            v_user_a, v_opp_b, 50.0, 50.0, 50.0, 50.0, 50.0, '{}'::jsonb, 80.0, 'MEDIUM', 'ELIGIBLE'
        );
        RAISE EXCEPTION 'RLS VIOLATION: User B inserted match score for User A!';
    EXCEPTION WHEN insufficient_privilege OR check_violation THEN
        RAISE NOTICE 'ASSERTION 10 PASSED: User B cannot insert match score under User A user_id';
    END;

    -- -------------------------------------------------------------------------
    -- 4. Anonymous Role Rejection
    -- -------------------------------------------------------------------------
    SET LOCAL ROLE anon;
    PERFORM set_config('request.jwt.claim.sub', '', true);
    PERFORM set_config('request.jwt.claim.role', 'anon', true);

    BEGIN
        SELECT COUNT(*) INTO v_count FROM public.match_scores;
        RAISE EXCEPTION 'SECURITY VIOLATION: Anon read match_scores table!';
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'ASSERTION 11 PASSED: Anon user cannot read match_scores (table permission denied)';
    END;

    BEGIN
        INSERT INTO public.match_scores (
            user_id, opportunity_id, overall_score, skills_score, eligibility_score,
            time_commitment_score, portfolio_score, contributing_factors
        ) VALUES (
            v_user_a, v_opp_b, 50.0, 50.0, 50.0, 50.0, 50.0, '{}'::jsonb
        );
        RAISE EXCEPTION 'SECURITY VIOLATION: Anon inserted into match_scores!';
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'ASSERTION 12 PASSED: Anon user cannot insert match scores';
    END;

    -- -------------------------------------------------------------------------
    -- 5. Backend Service Role with Identity Propagation
    -- -------------------------------------------------------------------------
    SET LOCAL ROLE hackforge_backend;

    -- 5.1 Backend with User A identity can read User A match score
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
    SELECT COUNT(*) INTO v_count FROM public.match_scores WHERE user_id = v_user_a;
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'BACKEND RLS FAILED: Backend user cannot read own match score (count = %)', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 13 PASSED: Backend user under identity context can read own match score';

    -- 5.2 Backend with Admin context can read all match scores
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    PERFORM set_config('request.jwt.claim.role', 'curator', true);
    PERFORM set_config('hackforge.is_admin', 'true', true);
    SELECT COUNT(*) INTO v_count FROM public.match_scores;
    IF v_count < 1 THEN
        RAISE EXCEPTION 'ADMIN RLS FAILED: Admin context cannot read match scores!';
    END IF;
    RAISE NOTICE 'ASSERTION 14 PASSED: Backend admin context can read all match scores';

    -- Cleanup test data
    DELETE FROM public.match_scores WHERE user_id IN (v_user_a, v_user_b);

    RAISE NOTICE '=== ALL 14 MATCHING SECURITY & RLS ASSERTIONS PASSED ===';
END $$;
