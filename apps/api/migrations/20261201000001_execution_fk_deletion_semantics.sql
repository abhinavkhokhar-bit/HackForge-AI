-- ==============================================================================
-- Migration: 20261201000001_execution_fk_deletion_semantics.sql
-- Description: Corrects composite foreign key ON DELETE SET NULL actions to use
--              column-list semantics (PostgreSQL 15+/16), ensuring that deleting
--              a milestone or strategy_run only nulls the optional reference
--              column (milestone_id / strategy_run_id) without attempting to null
--              NOT NULL parent/ownership columns (execution_plan_id, user_id,
--              opportunity_id).
-- ==============================================================================

-- 1. Correct execution_tasks -> execution_milestones composite FK
ALTER TABLE public.execution_tasks
    DROP CONSTRAINT IF EXISTS fk_execution_tasks_milestone_plan;

ALTER TABLE public.execution_tasks
    ADD CONSTRAINT fk_execution_tasks_milestone_plan
    FOREIGN KEY (milestone_id, execution_plan_id)
    REFERENCES public.execution_milestones(id, execution_plan_id)
    ON DELETE SET NULL (milestone_id);

COMMENT ON CONSTRAINT fk_execution_tasks_milestone_plan ON public.execution_tasks IS
    'Enforces that task milestone_id strictly belongs to the task parent execution_plan_id; deleting a milestone nulls only milestone_id while preserving execution_plan_id.';

-- 2. Correct execution_plans -> strategy_runs composite FK
ALTER TABLE public.execution_plans
    DROP CONSTRAINT IF EXISTS fk_execution_plans_strategy_user_opp;

ALTER TABLE public.execution_plans
    ADD CONSTRAINT fk_execution_plans_strategy_user_opp
    FOREIGN KEY (strategy_run_id, user_id, opportunity_id)
    REFERENCES public.strategy_runs(id, user_id, opportunity_id)
    ON DELETE SET NULL (strategy_run_id);

COMMENT ON CONSTRAINT fk_execution_plans_strategy_user_opp ON public.execution_plans IS
    'Enforces that execution plan strategy_run_id strictly belongs to the same user_id and opportunity_id; deleting a strategy_run nulls only strategy_run_id while preserving user_id and opportunity_id.';
