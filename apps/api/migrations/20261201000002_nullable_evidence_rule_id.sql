-- ==============================================================================
-- Migration: 20261201000002_nullable_evidence_rule_id.sql
-- Description: Allows requirement_evidence rows to attach directly to an
--              opportunity (opportunity_id) without requiring an
--              eligibility_rule_id, matching domain::RequirementEvidence and
--              existing RLS policies.
-- ==============================================================================

ALTER TABLE public.requirement_evidence
    ALTER COLUMN eligibility_rule_id DROP NOT NULL;

ALTER TABLE public.requirement_evidence
    DROP CONSTRAINT IF EXISTS chk_requirement_evidence_parent_present;

ALTER TABLE public.requirement_evidence
    ADD CONSTRAINT chk_requirement_evidence_parent_present
    CHECK (opportunity_id IS NOT NULL OR eligibility_rule_id IS NOT NULL);
