-- ------------------------------------------------------------------------------
-- Test Script: strategy_security_verify.sql
-- Description: Rigorous PostgreSQL 16 verification for strategy_runs schema,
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
    v_strategy_id UUID := gen_random_uuid();
    v_default_actionable BOOLEAN;
BEGIN
    RAISE NOTICE '=== STARTING STRATEGY INTELLIGENCE SECURITY & RLS VERIFICATION ===';

    -- Ensure test users exist in auth.users
    INSERT INTO auth.users (id, email) VALUES 
        (v_user_a, 'user_a_strat@hackforge.dev'),
        (v_user_b, 'user_b_strat@hackforge.dev'),
        (v_admin_id, 'admin_strat@hackforge.dev')
    ON CONFLICT (id) DO NOTHING;

    -- Clean existing test strategy runs
    DELETE FROM public.strategy_runs WHERE user_id IN (v_user_a, v_user_b);

    -- -------------------------------------------------------------------------
    -- 1. Check Constraint Verification
    -- -------------------------------------------------------------------------

    -- 1.1 Invalid generation_mode must fail
    BEGIN
        INSERT INTO public.strategy_runs (
            user_id, opportunity_id, generation_mode, algorithm_version,
            payload
        ) VALUES (
            v_user_a, v_opp_id, 'MAGIC_LLM_GEN', '1.0.0', '{}'::jsonb
        );
        RAISE EXCEPTION 'CHECK CONSTRAINT VIOLATION FAILED: Invalid generation_mode was accepted!';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'ASSERTION 1 PASSED: Invalid generation_mode rejected by check constraint';
    END;

    -- 1.2 Invalid concept_count (< 1 or > 3) must fail
    BEGIN
        INSERT INTO public.strategy_runs (
            user_id, opportunity_id, generation_mode, concept_count, payload
        ) VALUES (
            v_user_a, v_opp_id, 'DETERMINISTIC', 5, '{}'::jsonb
        );
        RAISE EXCEPTION 'CHECK CONSTRAINT VIOLATION FAILED: Invalid concept_count was accepted!';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'ASSERTION 2 PASSED: Invalid concept_count (> 3) rejected by check constraint';
    END;

    -- 1.3 Invalid eligibility_context must fail
    BEGIN
        INSERT INTO public.strategy_runs (
            user_id, opportunity_id, generation_mode, eligibility_context, payload
        ) VALUES (
            v_user_a, v_opp_id, 'DETERMINISTIC', 'MAYBE_ELIGIBLE', '{}'::jsonb
        );
        RAISE EXCEPTION 'CHECK CONSTRAINT VIOLATION FAILED: Invalid eligibility_context was accepted!';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'ASSERTION 3 PASSED: Invalid eligibility_context rejected by check constraint';
    END;

    -- -------------------------------------------------------------------------
    -- 2. Insert Base Record for User A & Verify is_actionable Default
    -- -------------------------------------------------------------------------
    INSERT INTO public.strategy_runs (
        id, user_id, opportunity_id, generation_mode, algorithm_version,
        selected_concept_id, concept_count, eligibility_context, payload
    ) VALUES (
        v_strategy_id, v_user_a, v_opp_id, 'DETERMINISTIC', '1.0.0',
        'concept-1', 2, 'ELIGIBLE', '{"title": "Test Strategy"}'::jsonb
    );

    SELECT is_actionable INTO v_default_actionable FROM public.strategy_runs WHERE id = v_strategy_id;
    IF v_default_actionable IS NOT FALSE THEN
        RAISE EXCEPTION 'DEFAULT VIOLATION: is_actionable must default to FALSE, got %', v_default_actionable;
    END IF;
    RAISE NOTICE 'ASSERTION 4 PASSED: is_actionable defaults to FALSE on unexplicit insert';

    -- 2.1 Unique constraint on (user_id, opportunity_id) & upsert
    INSERT INTO public.strategy_runs (
        user_id, opportunity_id, generation_mode, algorithm_version,
        selected_concept_id, concept_count, eligibility_context, is_actionable, payload
    ) VALUES (
        v_user_a, v_opp_id, 'AI_FALLBACK', '1.0.0',
        'concept-1', 2, 'ELIGIBLE', TRUE, '{"title": "Updated Strategy"}'::jsonb
    )
    ON CONFLICT (user_id, opportunity_id) DO UPDATE SET
        generation_mode = EXCLUDED.generation_mode,
        is_actionable = EXCLUDED.is_actionable,
        payload = EXCLUDED.payload;

    SELECT is_actionable INTO v_default_actionable FROM public.strategy_runs WHERE id = v_strategy_id;
    IF v_default_actionable IS NOT TRUE THEN
        RAISE EXCEPTION 'UPSERT FAILED: Expected is_actionable TRUE, got %', v_default_actionable;
    END IF;
    RAISE NOTICE 'ASSERTION 5 PASSED: Unique constraint and upsert behavior validated';

    -- -------------------------------------------------------------------------
    -- 3. Row-Level Security: Authenticated User Isolation
    -- -------------------------------------------------------------------------

    -- 3.1 User A can read own strategy run
    SET LOCAL ROLE authenticated;
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

    SELECT COUNT(*) INTO v_count FROM public.strategy_runs WHERE user_id = v_user_a;
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'RLS FAILED: User A cannot read own strategy run (count = %)', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 6 PASSED: User A can read own strategy run';

    -- 3.2 User B cannot read User A's strategy run
    PERFORM set_config('request.jwt.claim.sub', v_user_b::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

    SELECT COUNT(*) INTO v_count FROM public.strategy_runs WHERE user_id = v_user_a;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'RLS VIOLATION: User B can read User A strategy run! (count = %)', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 7 PASSED: User B cannot read User A strategy run (RLS returns 0 rows)';

    -- 3.3 User B cannot update User A's strategy run
    UPDATE public.strategy_runs SET generation_mode = 'DETERMINISTIC' WHERE user_id = v_user_a;
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'RLS VIOLATION: User B updated User A strategy run!';
    END IF;
    RAISE NOTICE 'ASSERTION 8 PASSED: User B cannot update User A strategy run (0 rows affected)';

    -- 3.4 User B cannot delete User A's strategy run
    DELETE FROM public.strategy_runs WHERE user_id = v_user_a;
    GET DIAGNOSTICS v_count = ROW_COUNT;
    IF v_count <> 0 THEN
        RAISE EXCEPTION 'RLS VIOLATION: User B deleted User A strategy run!';
    END IF;
    RAISE NOTICE 'ASSERTION 9 PASSED: User B cannot delete User A strategy run (0 rows affected)';

    -- 3.5 User B cannot insert strategy run under User A's user_id
    BEGIN
        INSERT INTO public.strategy_runs (
            user_id, opportunity_id, generation_mode, payload
        ) VALUES (
            v_user_a, v_opp_b, 'DETERMINISTIC', '{}'::jsonb
        );
        RAISE EXCEPTION 'RLS VIOLATION: User B inserted strategy run for User A!';
    EXCEPTION WHEN insufficient_privilege OR check_violation THEN
        RAISE NOTICE 'ASSERTION 10 PASSED: User B cannot insert strategy run under User A user_id';
    END;

    -- -------------------------------------------------------------------------
    -- 4. Anonymous Role Rejection
    -- -------------------------------------------------------------------------
    SET LOCAL ROLE anon;
    PERFORM set_config('request.jwt.claim.sub', '', true);
    PERFORM set_config('request.jwt.claim.role', 'anon', true);

    BEGIN
        SELECT COUNT(*) INTO v_count FROM public.strategy_runs;
        RAISE EXCEPTION 'SECURITY VIOLATION: Anon read strategy_runs table!';
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'ASSERTION 11 PASSED: Anon user cannot read strategy_runs (table permission denied)';
    END;

    BEGIN
        INSERT INTO public.strategy_runs (
            user_id, opportunity_id, generation_mode, payload
        ) VALUES (
            v_user_a, v_opp_b, 'DETERMINISTIC', '{}'::jsonb
        );
        RAISE EXCEPTION 'SECURITY VIOLATION: Anon inserted into strategy_runs!';
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'ASSERTION 12 PASSED: Anon user cannot insert into strategy_runs';
    END;

    -- -------------------------------------------------------------------------
    -- 5. Backend Service Role with Identity Propagation
    -- -------------------------------------------------------------------------
    SET LOCAL ROLE hackforge_backend;

    -- 5.1 Backend with User A identity can read User A strategy run
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);
    SELECT COUNT(*) INTO v_count FROM public.strategy_runs WHERE user_id = v_user_a;
    IF v_count <> 1 THEN
        RAISE EXCEPTION 'BACKEND RLS FAILED: Backend user cannot read own strategy run (count = %)', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 13 PASSED: Backend user under identity context can read own strategy run';

    -- 5.2 Backend with Admin context can read all strategy runs
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    PERFORM set_config('request.jwt.claim.role', 'curator', true);
    PERFORM set_config('hackforge.is_admin', 'true', true);
    SELECT COUNT(*) INTO v_count FROM public.strategy_runs;
    IF v_count < 1 THEN
        RAISE EXCEPTION 'ADMIN RLS FAILED: Admin context cannot read strategy runs!';
    END IF;
    RAISE NOTICE 'ASSERTION 14 PASSED: Backend admin context can read all strategy runs';

    -- Cleanup test data
    DELETE FROM public.strategy_runs WHERE user_id IN (v_user_a, v_user_b);

    RAISE NOTICE '=== ALL 14 STRATEGY SECURITY & RLS ASSERTIONS PASSED ===';
END $$;
