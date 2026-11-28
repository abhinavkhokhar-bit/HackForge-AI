-- ==============================================================================
-- Migration 0007: Deterministic Eligibility Engine Schema & Policy Hardening
-- ==============================================================================
-- Expands eligibility_rules categories and operators to support deterministic
-- profile attribute evaluation (graduation_year, degree_level, skill_technology,
-- experience_level) and operators (contains, all_of, any_of).
-- Hardens RLS policies on eligibility_assessments for authenticated and backend roles.
-- ==============================================================================

-- 1. Expand rule_category check constraint on eligibility_rules
ALTER TABLE public.eligibility_rules 
    DROP CONSTRAINT IF EXISTS eligibility_rules_rule_category_check;

ALTER TABLE public.eligibility_rules 
    ADD CONSTRAINT eligibility_rules_rule_category_check 
    CHECK (rule_category IN (
        'country_restriction', 'age_limit', 'student_status', 
        'graduation_year', 'degree_level', 'team_size', 
        'skill_technology', 'experience_level', 'format_attendance', 
        'hardware_software', 'prior_code_ip', 'custom'
    ));

-- 2. Expand rule_operator check constraint on eligibility_rules
ALTER TABLE public.eligibility_rules 
    DROP CONSTRAINT IF EXISTS eligibility_rules_rule_operator_check;

ALTER TABLE public.eligibility_rules 
    ADD CONSTRAINT eligibility_rules_rule_operator_check 
    CHECK (rule_operator IN (
        'equals', 'not_equals', 'in_set', 'not_in_set', 
        'gte', 'lte', 'between', 'boolean_flag', 'contains', 'all_of', 'any_of'
    ));

-- 3. Hardened RLS policies for eligibility_assessments
-- Ensure RLS is active and forced
ALTER TABLE public.eligibility_assessments ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.eligibility_assessments FORCE ROW LEVEL SECURITY;

-- Backend service user-scoped assessment management
DROP POLICY IF EXISTS "Backend user manages own assessments" ON public.eligibility_assessments;
CREATE POLICY "Backend user manages own assessments" ON public.eligibility_assessments
    FOR ALL TO hackforge_backend
    USING (user_id = public.current_user_id())
    WITH CHECK (user_id = public.current_user_id());

-- Backend service admin management for audit/curation
DROP POLICY IF EXISTS "Admin manages all assessments" ON public.eligibility_assessments;
CREATE POLICY "Admin manages all assessments" ON public.eligibility_assessments
    FOR ALL TO hackforge_backend
    USING (public.is_admin_transaction())
    WITH CHECK (public.is_admin_transaction());

-- Performance index for assessment lookups
CREATE INDEX IF NOT EXISTS idx_eligibility_assessments_user_opp 
    ON public.eligibility_assessments(user_id, opportunity_id);

CREATE INDEX IF NOT EXISTS idx_eligibility_assessments_evaluated_at 
    ON public.eligibility_assessments(evaluated_at DESC);
