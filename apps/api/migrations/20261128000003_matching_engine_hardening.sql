-- ------------------------------------------------------------------------------
-- Migration: 20261128000003_matching_engine_hardening.sql
-- Description: Sets match_scores.is_actionable default to FALSE to ensure safe
--              eligibility gating, and resets any non-eligible rows to is_actionable = FALSE.
-- ------------------------------------------------------------------------------

-- Invariant: An opportunity recommendation is never actionable by default.
-- Only verified ELIGIBLE candidates with sufficient data coverage (>= 40%)
-- are marked actionable by the deterministic matching engine.
ALTER TABLE public.match_scores 
    ALTER COLUMN is_actionable SET DEFAULT FALSE;

COMMENT ON COLUMN public.match_scores.is_actionable IS 
    'Indicates whether this match recommendation is actionable. Defaults to FALSE. Must be FALSE if eligibility is INELIGIBLE, NEEDS_VERIFICATION, or NOT_ASSESSED, or if data coverage is insufficient (< 40%).';

-- Reconcile existing records: ensure any non-eligible records are not actionable
UPDATE public.match_scores
SET is_actionable = FALSE
WHERE eligibility_status IN ('INELIGIBLE', 'NEEDS_VERIFICATION', 'NOT_ASSESSED');
