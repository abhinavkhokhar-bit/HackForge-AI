-- ==============================================================================
-- Migration 0003: Indexes and Query Optimizations
-- ==============================================================================
-- Optimizes query patterns, foreign key lookups, and sorting paths.
-- ==============================================================================

-- 1. user_profiles
CREATE INDEX idx_user_profiles_country ON public.user_profiles(country_code);
CREATE INDEX idx_user_profiles_skills ON public.user_profiles USING GIN(skills);
CREATE INDEX idx_user_profiles_primary_tech ON public.user_profiles USING GIN(primary_technologies);

-- 2. opportunities
CREATE INDEX idx_opportunities_status_deadline ON public.opportunities(status, submission_deadline_at);
CREATE INDEX idx_opportunities_format ON public.opportunities(format);
CREATE INDEX idx_opportunities_prize ON public.opportunities(total_prize_pool_usd DESC);
CREATE INDEX idx_opportunities_featured ON public.opportunities(is_featured) WHERE is_featured = TRUE;

-- 3. opportunity_sources
CREATE INDEX idx_opportunity_sources_opp ON public.opportunity_sources(opportunity_id);

-- 4. eligibility_rules
CREATE INDEX idx_eligibility_rules_opp ON public.eligibility_rules(opportunity_id);
CREATE INDEX idx_eligibility_rules_category ON public.eligibility_rules(rule_category);

-- 5. requirement_evidence
CREATE INDEX idx_requirement_evidence_rule ON public.requirement_evidence(eligibility_rule_id);
CREATE INDEX idx_requirement_evidence_source ON public.requirement_evidence(source_id);

-- 6. assessments and matching
CREATE INDEX idx_eligibility_assessments_lookup ON public.eligibility_assessments(user_id, opportunity_id);
CREATE INDEX idx_match_scores_ranking ON public.match_scores(user_id, overall_score DESC);

-- 7. saved_opportunities
CREATE INDEX idx_saved_opp_user_priority ON public.saved_opportunities(user_id, priority);

-- 8. project_profiles and child tables
CREATE INDEX idx_project_profiles_user ON public.project_profiles(user_id);
CREATE INDEX idx_project_profiles_opp ON public.project_profiles(opportunity_id);
CREATE INDEX idx_milestones_project_sort ON public.milestones(project_id, sort_order);
CREATE INDEX idx_milestones_due_at ON public.milestones(due_at) WHERE is_completed = FALSE;
CREATE INDEX idx_submission_checklists_project ON public.submission_checklists(project_id);

-- 9. audit_events
CREATE INDEX idx_audit_events_actor ON public.audit_events(actor_id, created_at DESC);
CREATE INDEX idx_audit_events_resource ON public.audit_events(resource_type, resource_id);
