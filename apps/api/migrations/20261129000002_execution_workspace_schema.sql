-- ==============================================================================
-- Migration: 20261129000002_execution_workspace_schema.sql
-- Description: Creates public.execution_plans, public.execution_milestones, and
--              public.execution_tasks with strict multi-tenant Row Level Security (RLS).
-- ==============================================================================

-- 1. Create execution_plans table
CREATE TABLE IF NOT EXISTS public.execution_plans (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES auth.users(id) ON DELETE CASCADE,
    opportunity_id UUID NOT NULL REFERENCES public.opportunities(id) ON DELETE CASCADE,
    strategy_run_id UUID REFERENCES public.strategy_runs(id) ON DELETE SET NULL,
    selected_concept_id TEXT,
    title TEXT NOT NULL CHECK (char_length(trim(title)) >= 1 AND char_length(title) <= 200),
    description TEXT,
    status TEXT NOT NULL DEFAULT 'NOT_STARTED'
        CHECK (status IN ('NOT_STARTED', 'IN_PROGRESS', 'BLOCKED', 'COMPLETED', 'ARCHIVED')),
    start_date DATE,
    target_completion_date DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_execution_plans_user_opp UNIQUE (user_id, opportunity_id)
);

COMMENT ON TABLE public.execution_plans IS
    'Stores user execution plans for turning an opportunity strategy into organized, trackable project execution milestones and tasks.';

-- 2. Create execution_milestones table
CREATE TABLE IF NOT EXISTS public.execution_milestones (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    execution_plan_id UUID NOT NULL REFERENCES public.execution_plans(id) ON DELETE CASCADE,
    title TEXT NOT NULL CHECK (char_length(trim(title)) >= 1 AND char_length(title) <= 200),
    description TEXT,
    sequence_order INT NOT NULL DEFAULT 1 CHECK (sequence_order >= 0),
    status TEXT NOT NULL DEFAULT 'NOT_STARTED'
        CHECK (status IN ('NOT_STARTED', 'IN_PROGRESS', 'BLOCKED', 'COMPLETED')),
    target_date DATE,
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

COMMENT ON TABLE public.execution_milestones IS
    'High-level project phases/milestones within an execution plan (e.g. Core Architecture, MVP Prototype, Submission Video).';

-- 3. Create execution_tasks table
CREATE TABLE IF NOT EXISTS public.execution_tasks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    execution_plan_id UUID NOT NULL REFERENCES public.execution_plans(id) ON DELETE CASCADE,
    milestone_id UUID REFERENCES public.execution_milestones(id) ON DELETE SET NULL,
    title TEXT NOT NULL CHECK (char_length(trim(title)) >= 1 AND char_length(title) <= 250),
    description TEXT,
    sequence_order INT NOT NULL DEFAULT 1 CHECK (sequence_order >= 0),
    status TEXT NOT NULL DEFAULT 'TODO'
        CHECK (status IN ('TODO', 'IN_PROGRESS', 'BLOCKED', 'COMPLETED')),
    priority TEXT NOT NULL DEFAULT 'MEDIUM'
        CHECK (priority IN ('LOW', 'MEDIUM', 'HIGH')),
    target_date DATE,
    notes TEXT,
    reference_url TEXT CHECK (reference_url IS NULL OR reference_url ~* '^https?://'),
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

COMMENT ON TABLE public.execution_tasks IS
    'Actionable tasks or checklist items tied to execution milestones and requirements.';

-- 4. Indexes for performance and isolation
CREATE INDEX IF NOT EXISTS idx_execution_plans_user_id
    ON public.execution_plans(user_id);

CREATE INDEX IF NOT EXISTS idx_execution_plans_user_opp
    ON public.execution_plans(user_id, opportunity_id);

CREATE INDEX IF NOT EXISTS idx_execution_plans_status
    ON public.execution_plans(user_id, status);

CREATE INDEX IF NOT EXISTS idx_execution_milestones_plan_order
    ON public.execution_milestones(execution_plan_id, sequence_order);

CREATE INDEX IF NOT EXISTS idx_execution_tasks_plan_milestone
    ON public.execution_tasks(execution_plan_id, milestone_id);

CREATE INDEX IF NOT EXISTS idx_execution_tasks_plan_order
    ON public.execution_tasks(execution_plan_id, sequence_order);

CREATE INDEX IF NOT EXISTS idx_execution_tasks_status
    ON public.execution_tasks(execution_plan_id, status);

-- 5. Row Level Security Configuration
ALTER TABLE public.execution_plans ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.execution_plans FORCE ROW LEVEL SECURITY;

ALTER TABLE public.execution_milestones ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.execution_milestones FORCE ROW LEVEL SECURITY;

ALTER TABLE public.execution_tasks ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.execution_tasks FORCE ROW LEVEL SECURITY;

-- Permissions Grants
GRANT SELECT, INSERT, UPDATE, DELETE ON public.execution_plans TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.execution_plans TO hackforge_backend;

GRANT SELECT, INSERT, UPDATE, DELETE ON public.execution_milestones TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.execution_milestones TO hackforge_backend;

GRANT SELECT, INSERT, UPDATE, DELETE ON public.execution_tasks TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.execution_tasks TO hackforge_backend;

-- Policies for public.execution_plans
DROP POLICY IF EXISTS "Users manage own execution plans" ON public.execution_plans;
CREATE POLICY "Users manage own execution plans" ON public.execution_plans
    FOR ALL TO authenticated
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

DROP POLICY IF EXISTS "Backend user manages own execution plans" ON public.execution_plans;
CREATE POLICY "Backend user manages own execution plans" ON public.execution_plans
    FOR ALL TO hackforge_backend
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

DROP POLICY IF EXISTS "Admin manages all execution plans" ON public.execution_plans;
CREATE POLICY "Admin manages all execution plans" ON public.execution_plans
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

-- Policies for public.execution_milestones
DROP POLICY IF EXISTS "Users manage own execution milestones" ON public.execution_milestones;
CREATE POLICY "Users manage own execution milestones" ON public.execution_milestones
    FOR ALL TO authenticated
    USING (
        EXISTS (
            SELECT 1 FROM public.execution_plans p
            WHERE p.id = execution_milestones.execution_plan_id
              AND p.user_id = public.current_user_id()
        )
    )
    WITH CHECK (
        EXISTS (
            SELECT 1 FROM public.execution_plans p
            WHERE p.id = execution_milestones.execution_plan_id
              AND p.user_id = public.current_user_id()
        )
    );

DROP POLICY IF EXISTS "Backend user manages own execution milestones" ON public.execution_milestones;
CREATE POLICY "Backend user manages own execution milestones" ON public.execution_milestones
    FOR ALL TO hackforge_backend
    USING (
        EXISTS (
            SELECT 1 FROM public.execution_plans p
            WHERE p.id = execution_milestones.execution_plan_id
              AND p.user_id = public.current_user_id()
        )
    )
    WITH CHECK (
        EXISTS (
            SELECT 1 FROM public.execution_plans p
            WHERE p.id = execution_milestones.execution_plan_id
              AND p.user_id = public.current_user_id()
        )
    );

DROP POLICY IF EXISTS "Admin manages all execution milestones" ON public.execution_milestones;
CREATE POLICY "Admin manages all execution milestones" ON public.execution_milestones
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

-- Policies for public.execution_tasks
DROP POLICY IF EXISTS "Users manage own execution tasks" ON public.execution_tasks;
CREATE POLICY "Users manage own execution tasks" ON public.execution_tasks
    FOR ALL TO authenticated
    USING (
        EXISTS (
            SELECT 1 FROM public.execution_plans p
            WHERE p.id = execution_tasks.execution_plan_id
              AND p.user_id = public.current_user_id()
        )
    )
    WITH CHECK (
        EXISTS (
            SELECT 1 FROM public.execution_plans p
            WHERE p.id = execution_tasks.execution_plan_id
              AND p.user_id = public.current_user_id()
        )
    );

DROP POLICY IF EXISTS "Backend user manages own execution tasks" ON public.execution_tasks;
CREATE POLICY "Backend user manages own execution tasks" ON public.execution_tasks
    FOR ALL TO hackforge_backend
    USING (
        EXISTS (
            SELECT 1 FROM public.execution_plans p
            WHERE p.id = execution_tasks.execution_plan_id
              AND p.user_id = public.current_user_id()
        )
    )
    WITH CHECK (
        EXISTS (
            SELECT 1 FROM public.execution_plans p
            WHERE p.id = execution_tasks.execution_plan_id
              AND p.user_id = public.current_user_id()
        )
    );

DROP POLICY IF EXISTS "Admin manages all execution tasks" ON public.execution_tasks;
CREATE POLICY "Admin manages all execution tasks" ON public.execution_tasks
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());
