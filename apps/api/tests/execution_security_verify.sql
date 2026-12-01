-- ------------------------------------------------------------------------------
-- Test Script: execution_security_verify.sql
-- Description: Rigorous PostgreSQL 16 verification for execution_plans,
--              execution_milestones, and execution_tasks schema, check constraints,
--              cascading/SET NULL column-list behavior, composite FK integrity,
--              and Row-Level Security (RLS) multi-tenant isolation.
-- ------------------------------------------------------------------------------

\set ON_ERROR_STOP on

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

    -- Ensure test opportunities exist in public.opportunities
    INSERT INTO public.opportunities (
        id, slug, title, organization_name, short_description, full_description,
        format, category, registration_start_at, submission_deadline_at,
        event_start_at, event_end_at, status, timezone
    ) VALUES (
        v_opp_a, 'exec-test-opp-a', 'Execution Test Opp A', 'HackForge Org', 'Short A', 'Full A',
        'online', 'hackathon', NOW() - INTERVAL '1 day', NOW() + INTERVAL '10 days',
        NOW(), NOW() + INTERVAL '11 days', 'active', 'UTC'
    ), (
        v_opp_b, 'exec-test-opp-b', 'Execution Test Opp B', 'HackForge Org', 'Short B', 'Full B',
        'online', 'hackathon', NOW() - INTERVAL '1 day', NOW() + INTERVAL '20 days',
        NOW(), NOW() + INTERVAL '21 days', 'published', 'UTC'
    )
    ON CONFLICT (id) DO NOTHING;

    -- Clean existing test execution plans & strategy runs
    DELETE FROM public.execution_plans WHERE user_id IN (v_user_a, v_user_b);
    DELETE FROM public.strategy_runs WHERE user_id IN (v_user_a, v_user_b);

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

    -- Create a valid plan for User A before testing task constraints
    INSERT INTO public.execution_plans (
        id, user_id, opportunity_id, title, status
    ) VALUES (
        v_plan_a, v_user_a, v_opp_a, 'User A Valid Plan', 'NOT_STARTED'
    );

    -- 1.3 Invalid task status must fail
    BEGIN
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

    -- 4.1 Switch to hackforge_backend role acting as User A
    SET LOCAL ROLE hackforge_backend;
    PERFORM set_config('request.jwt.claim.sub', v_user_a::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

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
    PERFORM set_config('request.jwt.claim.sub', v_user_b::text, true);
    PERFORM set_config('request.jwt.claim.role', 'authenticated', true);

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

    -- 4.3 Admin Transaction Bypass under hackforge_backend
    PERFORM set_config('request.jwt.claim.sub', v_admin_id::text, true);
    PERFORM set_config('request.jwt.claim.role', 'curator', true);

    -- Admin should see all plans
    SELECT COUNT(*) INTO v_count FROM public.execution_plans WHERE id IN (v_plan_a, v_plan_b);
    IF v_count != 2 THEN
        RAISE EXCEPTION 'ADMIN RLS FAILED: Admin cannot see all plans, count=%', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 13 PASSED: Admin transaction can see all execution plans';

    -- 4.4 Pooled Transaction Identity Cleanup Verification
    PERFORM set_config('request.jwt.claim.sub', '', true);
    PERFORM set_config('request.jwt.claim.role', '', true);

    SELECT COUNT(*) INTO v_count FROM public.execution_plans WHERE id IN (v_plan_a, v_plan_b);
    IF v_count != 0 THEN
        RAISE EXCEPTION 'IDENTITY CLEANUP FAILED: Unscoped hackforge_backend sees % plans after clearing identity', v_count;
    END IF;
    RAISE NOTICE 'ASSERTION 14 PASSED: Cleared transaction identity sees 0 execution plans under hackforge_backend';

    RESET ROLE;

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
    RAISE NOTICE 'ASSERTION 15 PASSED: Plan deletion cleanly cascaded to milestones and tasks';

    -- Cleanup Plan B
    DELETE FROM public.execution_plans WHERE id = v_plan_b;

    -- -------------------------------------------------------------------------
    -- 6. Composite FK Integrity & Column-List SET NULL Deletion Semantics
    -- -------------------------------------------------------------------------
    DECLARE
        v_plan_c UUID := gen_random_uuid();
        v_plan_d UUID := gen_random_uuid();
        v_ms_c UUID := gen_random_uuid();
        v_ms_d UUID := gen_random_uuid();
        v_task_c UUID := gen_random_uuid();
        v_strat_a UUID := gen_random_uuid();
        v_strat_b UUID := gen_random_uuid();
        v_check_ms UUID;
        v_check_plan UUID;
        v_check_strat UUID;
        v_check_user UUID;
        v_check_opp UUID;
    BEGIN
        -- Create Plan C (User A, Opp A) and Plan D (User B, Opp B)
        INSERT INTO public.execution_plans (id, user_id, opportunity_id, title)
            VALUES (v_plan_c, v_user_a, v_opp_a, 'Plan C');
        INSERT INTO public.execution_plans (id, user_id, opportunity_id, title)
            VALUES (v_plan_d, v_user_b, v_opp_b, 'Plan D');

        -- Create Milestone on Plan C and Milestone on Plan D
        INSERT INTO public.execution_milestones (id, execution_plan_id, title)
            VALUES (v_ms_c, v_plan_c, 'Milestone on Plan C');
        INSERT INTO public.execution_milestones (id, execution_plan_id, title)
            VALUES (v_ms_d, v_plan_d, 'Milestone on Plan D');

        -- 6.1 Cross-plan milestone attachment must be rejected by composite foreign key
        BEGIN
            INSERT INTO public.execution_tasks (execution_plan_id, milestone_id, title)
                VALUES (v_plan_c, v_ms_d, 'Malicious Cross-Plan Task');
            RAISE EXCEPTION 'COMPOSITE FK VIOLATION FAILED: Cross-plan milestone attachment was accepted!';
        EXCEPTION WHEN foreign_key_violation THEN
            RAISE NOTICE 'ASSERTION 16 PASSED: Cross-plan milestone attachment rejected by composite foreign key';
        END;

        -- 6.2 Deleting a milestone must null ONLY milestone_id and preserve task + execution_plan_id
        INSERT INTO public.execution_tasks (id, execution_plan_id, milestone_id, title)
            VALUES (v_task_c, v_plan_c, v_ms_c, 'Task on Plan C Milestone C');

        DELETE FROM public.execution_milestones WHERE id = v_ms_c;

        SELECT milestone_id, execution_plan_id INTO v_check_ms, v_check_plan
            FROM public.execution_tasks WHERE id = v_task_c;

        IF NOT FOUND THEN
            RAISE EXCEPTION 'DELETION SEMANTICS FAILED: Task was deleted when milestone was deleted!';
        END IF;
        IF v_check_ms IS NOT NULL THEN
            RAISE EXCEPTION 'DELETION SEMANTICS FAILED: Task milestone_id was not nulled (%)', v_check_ms;
        END IF;
        IF v_check_plan != v_plan_c THEN
            RAISE EXCEPTION 'DELETION SEMANTICS FAILED: Task execution_plan_id changed to %', v_check_plan;
        END IF;
        RAISE NOTICE 'ASSERTION 17 PASSED: Deleting milestone preserved task and execution_plan_id while setting milestone_id = NULL';

        -- 6.3 Cross-tenant strategy attachment must be rejected by composite foreign key
        INSERT INTO public.strategy_runs (id, user_id, opportunity_id, generation_mode, payload)
            VALUES (v_strat_a, v_user_a, v_opp_a, 'DETERMINISTIC', '{"title": "User A Strat"}'::jsonb);
        INSERT INTO public.strategy_runs (id, user_id, opportunity_id, generation_mode, payload)
            VALUES (v_strat_b, v_user_b, v_opp_b, 'DETERMINISTIC', '{"title": "User B Strat"}'::jsonb);

        -- Link valid same-user, same-opportunity strategy run to Plan C
        UPDATE public.execution_plans SET strategy_run_id = v_strat_a WHERE id = v_plan_c;

        -- Attempt to attach User B strategy run to User A Plan C
        BEGIN
            UPDATE public.execution_plans SET strategy_run_id = v_strat_b WHERE id = v_plan_c;
            RAISE EXCEPTION 'COMPOSITE FK VIOLATION FAILED: Cross-tenant strategy association was accepted!';
        EXCEPTION WHEN foreign_key_violation THEN
            RAISE NOTICE 'ASSERTION 18 PASSED: Cross-tenant strategy association rejected by composite foreign key';
        END;

        -- 6.4 Deleting a strategy_run must null ONLY strategy_run_id and preserve execution_plan + user_id + opportunity_id
        DELETE FROM public.strategy_runs WHERE id = v_strat_a;

        SELECT strategy_run_id, user_id, opportunity_id INTO v_check_strat, v_check_user, v_check_opp
            FROM public.execution_plans WHERE id = v_plan_c;

        IF NOT FOUND THEN
            RAISE EXCEPTION 'DELETION SEMANTICS FAILED: Execution plan was deleted when strategy_run was deleted!';
        END IF;
        IF v_check_strat IS NOT NULL THEN
            RAISE EXCEPTION 'DELETION SEMANTICS FAILED: Plan strategy_run_id was not nulled (%)', v_check_strat;
        END IF;
        IF v_check_user != v_user_a OR v_check_opp != v_opp_a THEN
            RAISE EXCEPTION 'DELETION SEMANTICS FAILED: Plan ownership fields mutated (user=%, opp=%)', v_check_user, v_check_opp;
        END IF;
        RAISE NOTICE 'ASSERTION 19 PASSED: Deleting strategy_run preserved execution_plan, user_id, and opportunity_id while setting strategy_run_id = NULL';

        -- 6.5 Cleanup audit test records
        DELETE FROM public.execution_plans WHERE id IN (v_plan_c, v_plan_d);
        DELETE FROM public.strategy_runs WHERE id = v_strat_b;
        RAISE NOTICE 'ASSERTION 20 PASSED: Audit test records cleaned up successfully';
    END;

    RAISE NOTICE '=== ALL 20 EXECUTION WORKSPACE SECURITY & RLS ASSERTIONS PASSED ===';
END $$;
