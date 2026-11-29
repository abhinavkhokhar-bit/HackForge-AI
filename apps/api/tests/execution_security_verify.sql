-- ------------------------------------------------------------------------------
-- Test Script: execution_security_verify.sql
-- Description: Rigorous PostgreSQL 16 verification for execution_plans,
--              execution_milestones, and execution_tasks schema, check constraints,
--              cascading behavior, and Row-Level Security (RLS) multi-tenant isolation.
-- ------------------------------------------------------------------------------

DO $$
DECLARE
    v_user_a UUID := '11111111-1111-4111-8111-111111111111';
    v_user_b UUID := '22222222-2222-4222-8222-222222222222';
    v_admin_id UUID := '99999999-9999-4999-8999-999999999999';
    v_opp_a UUID := 'c1f7b779-1bf4-4f68-98e3-0d5b4528148e';
    v_opp_b UUID := 'd2e8c880-2cf5-4f79-a9f4-1e6c5639259f';
    v_plan_a UUID := gen_random_uuid();
    v_plan_b UUID := gen_random_uuid();
    v_ms_a UUID := gen_random_uuid();
    v_task_a UUID := gen_random_uuid();
    v_count INT;
BEGIN
    RAISE NOTICE '=== STARTING EXECUTION WORKSPACE SECURITY & RLS VERIFICATION ===';

    -- Ensure test users exist in auth.users
    INSERT INTO auth.users (id, email) VALUES 
        (v_user_a, 'user_a_exec@hackforge.dev'),
        (v_user_b, 'user_b_exec@hackforge.dev'),
        (v_admin_id, 'admin_exec@hackforge.dev')
    ON CONFLICT (id) DO NOTHING;

    -- Clean existing test execution plans
    DELETE FROM public.execution_plans WHERE user_id IN (v_user_a, v_user_b);

    -- -------------------------------------------------------------------------
    -- 1. Check Constraint Verification
    -- -------------------------------------------------------------------------

    -- 1.1 Invalid plan status must fail
    BEGIN
        INSERT INTO public.execution_plans (
            user_id, opportunity_id, title, status
        ) VALUES (
            v_user_a, v_opp_a, 'Invalid Plan', 'FINISHED_MAYBE'
        );
        RAISE EXCEPTION 'CHECK CONSTRAINT VIOLATION FAILED: Invalid plan status was accepted!';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'ASSERTION 1 PASSED: Invalid plan status rejected by check constraint';
    END;

    -- 1.2 Empty or whitespace plan title must fail
    BEGIN
        INSERT INTO public.execution_plans (
            user_id, opportunity_id, title
        ) VALUES (
            v_user_a, v_opp_a, '   '
        );
        RAISE EXCEPTION 'CHECK CONSTRAINT VIOLATION FAILED: Empty plan title was accepted!';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'ASSERTION 2 PASSED: Empty plan title rejected by check constraint';
    END;

    -- 1.3 Invalid task status must fail
    BEGIN
        -- First create a valid plan for User A
        INSERT INTO public.execution_plans (
            id, user_id, opportunity_id, title, status
        ) VALUES (
            v_plan_a, v_user_a, v_opp_a, 'User A Valid Plan', 'NOT_STARTED'
        );

        INSERT INTO public.execution_tasks (
            execution_plan_id, title, status
        ) VALUES (
            v_plan_a, 'Invalid Task', 'ALMOST_DONE'
        );
        RAISE EXCEPTION 'CHECK CONSTRAINT VIOLATION FAILED: Invalid task status was accepted!';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'ASSERTION 3 PASSED: Invalid task status rejected by check constraint';
    END;

    -- 1.4 Invalid task priority must fail
    BEGIN
        INSERT INTO public.execution_tasks (
            execution_plan_id, title, priority
        ) VALUES (
            v_plan_a, 'Invalid Priority Task', 'URGENT_NOW'
        );
        RAISE EXCEPTION 'CHECK CONSTRAINT VIOLATION FAILED: Invalid task priority was accepted!';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'ASSERTION 4 PASSED: Invalid task priority rejected by check constraint';
    END;

    -- 1.5 Invalid task reference URL must fail
    BEGIN
        INSERT INTO public.execution_tasks (
            execution_plan_id, title, reference_url
        ) VALUES (
            v_plan_a, 'Bad URL Task', 'javascript:alert(1)'
        );
        RAISE EXCEPTION 'CHECK CONSTRAINT VIOLATION FAILED: Malformed reference_url was accepted!';
    EXCEPTION WHEN check_violation THEN
        RAISE NOTICE 'ASSERTION 5 PASSED: Malformed reference_url rejected by check constraint';
    END;

    -- -------------------------------------------------------------------------
    -- 2. Unique Constraint on (user_id, opportunity_id)
    -- -------------------------------------------------------------------------
    BEGIN
        INSERT INTO public.execution_plans (
            user_id, opportunity_id, title
        ) VALUES (
            v_user_a, v_opp_a, 'Duplicate Plan for User A'
        );
        RAISE EXCEPTION 'UNIQUE CONSTRAINT VIOLATION FAILED: Duplicate (user_id, opportunity_id) was accepted!';
    EXCEPTION WHEN unique_violation THEN
        RAISE NOTICE 'ASSERTION 6 PASSED: Duplicate (user_id, opportunity_id) rejected by unique constraint';
    END;

    -- -------------------------------------------------------------------------
    -- 3. Milestones and Tasks Creation with Parent Relationship
    -- -------------------------------------------------------------------------
    INSERT INTO public.execution_milestones (
        id, execution_plan_id, title, sequence_order, status
    ) VALUES (
        v_ms_a, v_plan_a, 'Phase 1: Architecture', 1, 'IN_PROGRESS'
    );

    INSERT INTO public.execution_tasks (
        id, execution_plan_id, milestone_id, title, sequence_order, status, priority, reference_url
    ) VALUES (
        v_task_a, v_plan_a, v_ms_a, 'Setup Rust Scaffold', 1, 'COMPLETED', 'HIGH', 'https://github.com/example/scaffold'
    );

    RAISE NOTICE 'ASSERTION 7 PASSED: Valid milestone and task created for plan';

    -- Create Plan B for User B
    INSERT INTO public.execution_plans (
        id, user_id, opportunity_id, title, status
    ) VALUES (
        v_plan_b, v_user_b, v_opp_b, 'User B Separate Plan', 'IN_PROGRESS'
    );

    -- -------------------------------------------------------------------------
    -- 4. Multi-Tenant Row Level Security (RLS) Verification
    -- -------------------------------------------------------------------------

    -- 4.1 Switch to hackforge_backend context acting as User A
    PERFORM public.set_transaction_identity(v_user_a);

    -- User A should see only their own plan
    SELECT COUNT(*) INTO v_count FROM public.execution_plans;
    IF v_count != 1 THEN
        RAISE EXCEPTION 'RLS ISOLATION FAILED: User A sees % plans instead of 1', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 8 PASSED: User A sees exactly their own plan under RLS';

    -- User A cannot read User B's plan
    SELECT COUNT(*) INTO v_count FROM public.execution_plans WHERE id = v_plan_b;
    IF v_count != 0 THEN
        RAISE EXCEPTION 'RLS ISOLATION FAILED: User A can see User B plan!';
    END IF;
    RAISE NOTICE 'ASSERTION 9 PASSED: User A cannot read User B plan';

    -- User A cannot attach a milestone to User B's plan
    BEGIN
        INSERT INTO public.execution_milestones (
            execution_plan_id, title, sequence_order
        ) VALUES (
            v_plan_b, 'Malicious Milestone', 1
        );
        RAISE EXCEPTION 'RLS CHECK VIOLATION FAILED: User A attached milestone to User B plan!';
    EXCEPTION WHEN insufficient_privilege OR check_violation THEN
        RAISE NOTICE 'ASSERTION 10 PASSED: User A blocked from attaching milestone to User B plan';
    END;

    -- User A cannot attach a task to User B's plan
    BEGIN
        INSERT INTO public.execution_tasks (
            execution_plan_id, title, status
        ) VALUES (
            v_plan_b, 'Malicious Task', 'TODO'
        );
        RAISE EXCEPTION 'RLS CHECK VIOLATION FAILED: User A attached task to User B plan!';
    EXCEPTION WHEN insufficient_privilege OR check_violation THEN
        RAISE NOTICE 'ASSERTION 11 PASSED: User A blocked from attaching task to User B plan';
    END;

    -- 4.2 Switch context to User B
    PERFORM public.set_transaction_identity(v_user_b);

    -- User B cannot see User A's plan, milestones, or tasks
    SELECT COUNT(*) INTO v_count FROM public.execution_plans WHERE id = v_plan_a;
    IF v_count != 0 THEN
        RAISE EXCEPTION 'RLS ISOLATION FAILED: User B can see User A plan!';
    END IF;

    SELECT COUNT(*) INTO v_count FROM public.execution_milestones WHERE id = v_ms_a;
    IF v_count != 0 THEN
        RAISE EXCEPTION 'RLS ISOLATION FAILED: User B can see User A milestone!';
    END IF;

    SELECT COUNT(*) INTO v_count FROM public.execution_tasks WHERE id = v_task_a;
    IF v_count != 0 THEN
        RAISE EXCEPTION 'RLS ISOLATION FAILED: User B can see User A task!';
    END IF;
    RAISE NOTICE 'ASSERTION 12 PASSED: User B cannot see User A plan, milestones, or tasks';

    -- 4.3 Admin Transaction Bypass
    PERFORM public.set_admin_transaction_identity(v_admin_id);

    -- Admin should see all plans
    SELECT COUNT(*) INTO v_count FROM public.execution_plans WHERE id IN (v_plan_a, v_plan_b);
    IF v_count != 2 THEN
        RAISE EXCEPTION 'ADMIN RLS FAILED: Admin cannot see all plans, count=%', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 13 PASSED: Admin transaction can see all execution plans';

    -- Reset context
    PERFORM public.clear_transaction_identity();

    -- -------------------------------------------------------------------------
    -- 5. Foreign Key Cascades: Deleting plan deletes child milestones and tasks
    -- -------------------------------------------------------------------------
    DELETE FROM public.execution_plans WHERE id = v_plan_a;

    SELECT COUNT(*) INTO v_count FROM public.execution_milestones WHERE id = v_ms_a;
    IF v_count != 0 THEN
        RAISE EXCEPTION 'CASCADE FAILED: Deleting plan did not cascade to milestones!';
    END IF;

    SELECT COUNT(*) INTO v_count FROM public.execution_tasks WHERE id = v_task_a;
    IF v_count != 0 THEN
        RAISE EXCEPTION 'CASCADE FAILED: Deleting plan did not cascade to tasks!';
    END IF;
    RAISE NOTICE 'ASSERTION 14 PASSED: Plan deletion cleanly cascaded to milestones and tasks';

    -- Cleanup Plan B
    DELETE FROM public.execution_plans WHERE id = v_plan_b;

    -- -------------------------------------------------------------------------
    -- 6. Critical Integrity Invariants (Prompt 11 Audit Hardening)
    -- -------------------------------------------------------------------------

    -- 6.1 Cross-plan milestone attachment must be rejected by composite foreign key
    DECLARE
        v_plan_c UUID := gen_random_uuid();
        v_plan_d UUID := gen_random_uuid();
        v_ms_d UUID := gen_random_uuid();
        v_strat_b UUID := gen_random_uuid();
    BEGIN
        -- Create Plan C and Plan D for User A
        INSERT INTO public.execution_plans (id, user_id, opportunity_id, title)
            VALUES (v_plan_c, v_user_a, v_opp_a, 'Plan C');
        INSERT INTO public.execution_plans (id, user_id, opportunity_id, title)
            VALUES (v_plan_d, v_user_a, v_opp_b, 'Plan D');

        -- Create Milestone on Plan D
        INSERT INTO public.execution_milestones (id, execution_plan_id, title)
            VALUES (v_ms_d, v_plan_d, 'Milestone on Plan D');

        -- Attempt to create a task on Plan C referencing Milestone on Plan D
        BEGIN
            INSERT INTO public.execution_tasks (execution_plan_id, milestone_id, title)
                VALUES (v_plan_c, v_ms_d, 'Malicious Cross-Plan Task');
            RAISE EXCEPTION 'COMPOSITE FK VIOLATION FAILED: Cross-plan milestone attachment was accepted!';
        EXCEPTION WHEN foreign_key_violation THEN
            RAISE NOTICE 'ASSERTION 15 PASSED: Cross-plan milestone attachment rejected by composite foreign key';
        END;

        -- 6.2 Cross-tenant strategy attachment must be rejected by composite foreign key
        -- Insert a strategy run for User B on Opp B
        INSERT INTO public.strategy_runs (id, user_id, opportunity_id, generation_mode, payload)
            VALUES (v_strat_b, v_user_b, v_opp_b, 'DETERMINISTIC', '{"title": "User B Strat"}'::jsonb)
        ON CONFLICT (user_id, opportunity_id) DO NOTHING;

        -- Attempt to attach User B strategy run to User A plan
        BEGIN
            UPDATE public.execution_plans SET strategy_run_id = v_strat_b WHERE id = v_plan_c;
            RAISE EXCEPTION 'COMPOSITE FK VIOLATION FAILED: Cross-tenant strategy association was accepted!';
        EXCEPTION WHEN foreign_key_violation THEN
            RAISE NOTICE 'ASSERTION 16 PASSED: Cross-tenant strategy association rejected by composite foreign key';
        END;

        -- 6.3 Cleanup audit test records
        DELETE FROM public.execution_plans WHERE id IN (v_plan_c, v_plan_d);
        DELETE FROM public.strategy_runs WHERE id = v_strat_b;
        RAISE NOTICE 'ASSERTION 17 PASSED: Audit test records cleaned up successfully';
    END;

    RAISE NOTICE '=== ALL 17 EXECUTION WORKSPACE SECURITY & RLS ASSERTIONS PASSED ===';
END $$;
