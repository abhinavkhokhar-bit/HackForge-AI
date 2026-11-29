-- ==============================================================================
-- Migration: 20261129000003_execution_workspace_integrity.sql
-- Description: Hardens database integrity invariants for execution workspace:
--              1. Composite foreign key enforcing that execution_tasks can ONLY
--                 reference milestones belonging to the SAME execution_plan.
--              2. Composite foreign key enforcing that execution_plans can ONLY
--                 associate with a strategy_run belonging to the SAME user and
--                 SAME opportunity.
-- ==============================================================================

-- 1. Ensure (id, execution_plan_id) is unique on public.execution_milestones
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'uq_execution_milestones_id_plan'
    ) THEN
        ALTER TABLE public.execution_milestones
            ADD CONSTRAINT uq_execution_milestones_id_plan UNIQUE (id, execution_plan_id);
    END IF;
END $$;

-- 2. Replace single-column FK on execution_tasks with composite FK to milestone and plan
DO $$
BEGIN
    -- Drop existing simple FK if present
    ALTER TABLE public.execution_tasks
        DROP CONSTRAINT IF EXISTS execution_tasks_milestone_id_fkey;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'fk_execution_tasks_milestone_plan'
    ) THEN
        ALTER TABLE public.execution_tasks
            ADD CONSTRAINT fk_execution_tasks_milestone_plan
            FOREIGN KEY (milestone_id, execution_plan_id)
            REFERENCES public.execution_milestones(id, execution_plan_id)
            ON DELETE SET NULL;
    END IF;
END $$;

-- 3. Ensure (id, user_id, opportunity_id) is unique on public.strategy_runs
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'uq_strategy_runs_id_user_opp'
    ) THEN
        ALTER TABLE public.strategy_runs
            ADD CONSTRAINT uq_strategy_runs_id_user_opp UNIQUE (id, user_id, opportunity_id);
    END IF;
END $$;

-- 4. Replace simple FK on execution_plans with composite FK to strategy_runs (id, user_id, opportunity_id)
DO $$
BEGIN
    -- Drop existing simple FK if present
    ALTER TABLE public.execution_plans
        DROP CONSTRAINT IF EXISTS execution_plans_strategy_run_id_fkey;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'fk_execution_plans_strategy_user_opp'
    ) THEN
        ALTER TABLE public.execution_plans
            ADD CONSTRAINT fk_execution_plans_strategy_user_opp
            FOREIGN KEY (strategy_run_id, user_id, opportunity_id)
            REFERENCES public.strategy_runs(id, user_id, opportunity_id)
            ON DELETE SET NULL;
    END IF;
END $$;

COMMENT ON CONSTRAINT fk_execution_tasks_milestone_plan ON public.execution_tasks IS
    'Enforces that task milestone_id strictly belongs to the task parent execution_plan_id (prevents cross-plan milestone attachment).';

COMMENT ON CONSTRAINT fk_execution_plans_strategy_user_opp ON public.execution_plans IS
    'Enforces that execution plan strategy_run_id strictly belongs to the same user_id and same opportunity_id (prevents cross-tenant/cross-opportunity strategy hijacking).';
