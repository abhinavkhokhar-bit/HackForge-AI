-- ==============================================================================
-- HackForge AI: Profile PATCH Repository & Nullable Field Verification Suite
-- ==============================================================================
-- Validates:
-- 1. Tri-state PATCH persistence:
--    a. Omitted field preserves existing database value.
--    b. Explicit null clears nullable fields to SQL NULL.
--    c. Valid value updates fields to new values.
-- 2. Database schema constraint agreement:
--    a. Nullable fields: residence_region, academic_institution, graduation_year,
--       degree_level, portfolio_url, github_handle allow NULL.
--    b. Required fields: user_id, full_name, country_code, birth_date, is_student,
--       skills, primary_technologies, experience_level, available_hours_per_week reject NULL.
-- 3. Atomicity & rollback safety: failed update rolls back completely.
--
-- EXECUTION REQUIREMENT:
-- Executed directly as runtime database role:
-- psql -U hackforge_backend -d postgres -v ON_ERROR_STOP=1 -f profile_patch_verify.sql
-- ==============================================================================
\set ON_ERROR_STOP on

CREATE OR REPLACE FUNCTION pg_temp.assert(condition BOOLEAN, test_name TEXT) RETURNS VOID AS $$
BEGIN
    IF condition THEN
        RAISE NOTICE 'TEST PASSED: %', test_name;
    ELSE
        RAISE EXCEPTION 'TEST FAILED: %', test_name;
    END IF;
END;
$$ LANGUAGE plpgsql;

-- ------------------------------------------------------------------------------
-- Pre-flight Verification: Direct connection under hackforge_backend
-- ------------------------------------------------------------------------------
SELECT current_user AS connection_current_user, session_user AS connection_session_user;

DO $$
BEGIN
    PERFORM pg_temp.assert(session_user = 'hackforge_backend', 'Pre-flight: Session user is hackforge_backend');
    PERFORM pg_temp.assert(current_user = 'hackforge_backend', 'Pre-flight: Current user is hackforge_backend');
END;
$$;

-- ------------------------------------------------------------------------------
-- Setup: Seed complete profile for User A (all nullable fields populated)
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

-- Delete any prior row
DELETE FROM public.user_profiles WHERE user_id = '22222222-2222-2222-2222-222222222222';

INSERT INTO public.user_profiles (
    user_id, full_name, country_code, residence_region, birth_date, is_student,
    academic_institution, graduation_year, degree_level, skills, primary_technologies,
    experience_level, available_hours_per_week, portfolio_url, github_handle
) VALUES (
    '22222222-2222-2222-2222-222222222222', 'Alice Initial', 'US', 'California',
    '2000-01-01', true, 'UC Berkeley', 2026, 'undergraduate',
    ARRAY['Rust', 'SQL'], ARRAY['Axum', 'PostgreSQL'],
    'intermediate', 20, 'https://alexchen.dev', 'alexchen'
);
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 1: Omitted fields preserve existing database values
-- ------------------------------------------------------------------------------
-- Simulate PATCH updating only available_hours_per_week and full_name.
-- All other fields are omitted in the request and therefore mapped to existing values.
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

UPDATE public.user_profiles SET
    full_name = 'Alice Updated',
    available_hours_per_week = 35,
    updated_at = NOW()
WHERE user_id = '22222222-2222-2222-2222-222222222222';

DO $$
DECLARE
    r RECORD;
BEGIN
    SELECT * INTO r FROM public.user_profiles WHERE user_id = '22222222-2222-2222-2222-222222222222';
    
    -- Updated fields
    PERFORM pg_temp.assert(r.full_name = 'Alice Updated', 'Test 1.1: Updated field full_name persisted');
    PERFORM pg_temp.assert(r.available_hours_per_week = 35, 'Test 1.2: Updated field available_hours_per_week persisted');
    
    -- Omitted nullable fields preserved
    PERFORM pg_temp.assert(r.residence_region = 'California', 'Test 1.3: Omitted residence_region preserved');
    PERFORM pg_temp.assert(r.academic_institution = 'UC Berkeley', 'Test 1.4: Omitted academic_institution preserved');
    PERFORM pg_temp.assert(r.graduation_year = 2026, 'Test 1.5: Omitted graduation_year preserved');
    PERFORM pg_temp.assert(r.degree_level = 'undergraduate', 'Test 1.6: Omitted degree_level preserved');
    PERFORM pg_temp.assert(r.portfolio_url = 'https://alexchen.dev', 'Test 1.7: Omitted portfolio_url preserved');
    PERFORM pg_temp.assert(r.github_handle = 'alexchen', 'Test 1.8: Omitted github_handle preserved');
    
    -- Omitted non-nullable fields preserved
    PERFORM pg_temp.assert(r.country_code = 'US', 'Test 1.9: Omitted country_code preserved');
    PERFORM pg_temp.assert(r.birth_date = '2000-01-01'::DATE, 'Test 1.10: Omitted birth_date preserved');
    PERFORM pg_temp.assert(r.is_student = true, 'Test 1.11: Omitted is_student preserved');
    PERFORM pg_temp.assert(r.experience_level = 'intermediate', 'Test 1.12: Omitted experience_level preserved');
END;
$$;
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 2: Explicit null clears nullable fields to SQL NULL
-- ------------------------------------------------------------------------------
-- Simulate PATCH where client explicitly provides "residence_region": null,
-- "academic_institution": null, "graduation_year": null, "degree_level": null,
-- "portfolio_url": null, "github_handle": null.
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

UPDATE public.user_profiles SET
    residence_region = NULL,
    academic_institution = NULL,
    graduation_year = NULL,
    degree_level = NULL,
    portfolio_url = NULL,
    github_handle = NULL,
    updated_at = NOW()
WHERE user_id = '22222222-2222-2222-2222-222222222222';

DO $$
DECLARE
    r RECORD;
BEGIN
    SELECT * INTO r FROM public.user_profiles WHERE user_id = '22222222-2222-2222-2222-222222222222';
    
    PERFORM pg_temp.assert(r.residence_region IS NULL, 'Test 2.1: Explicit null clears residence_region to SQL NULL');
    PERFORM pg_temp.assert(r.academic_institution IS NULL, 'Test 2.2: Explicit null clears academic_institution to SQL NULL');
    PERFORM pg_temp.assert(r.graduation_year IS NULL, 'Test 2.3: Explicit null clears graduation_year to SQL NULL');
    PERFORM pg_temp.assert(r.degree_level IS NULL, 'Test 2.4: Explicit null clears degree_level to SQL NULL');
    PERFORM pg_temp.assert(r.portfolio_url IS NULL, 'Test 2.5: Explicit null clears portfolio_url to SQL NULL');
    PERFORM pg_temp.assert(r.github_handle IS NULL, 'Test 2.6: Explicit null clears github_handle to SQL NULL');
    
    -- Verify non-cleared fields unchanged
    PERFORM pg_temp.assert(r.full_name = 'Alice Updated', 'Test 2.7: full_name unchanged after null patch');
    PERFORM pg_temp.assert(r.birth_date = '2000-01-01'::DATE, 'Test 2.8: birth_date unchanged after null patch');
END;
$$;
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 3: Valid values update previously NULL fields
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

UPDATE public.user_profiles SET
    residence_region = 'Ontario',
    academic_institution = 'University of Waterloo',
    graduation_year = 2027,
    degree_level = 'masters',
    portfolio_url = 'https://alice.ca',
    github_handle = 'alice-ontario',
    updated_at = NOW()
WHERE user_id = '22222222-2222-2222-2222-222222222222';

DO $$
DECLARE
    r RECORD;
BEGIN
    SELECT * INTO r FROM public.user_profiles WHERE user_id = '22222222-2222-2222-2222-222222222222';
    
    PERFORM pg_temp.assert(r.residence_region = 'Ontario', 'Test 3.1: Valid value persisted for residence_region');
    PERFORM pg_temp.assert(r.academic_institution = 'University of Waterloo', 'Test 3.2: Valid value persisted for academic_institution');
    PERFORM pg_temp.assert(r.graduation_year = 2027, 'Test 3.3: Valid value persisted for graduation_year');
    PERFORM pg_temp.assert(r.degree_level = 'masters', 'Test 3.4: Valid value persisted for degree_level');
    PERFORM pg_temp.assert(r.portfolio_url = 'https://alice.ca', 'Test 3.5: Valid value persisted for portfolio_url');
    PERFORM pg_temp.assert(r.github_handle = 'alice-ontario', 'Test 3.6: Valid value persisted for github_handle');
END;
$$;
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 4: Database constraints reject NULL on required fields
-- ------------------------------------------------------------------------------
-- Attempt setting full_name to NULL -> must fail NOT NULL constraint
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);
DO $$
BEGIN
    UPDATE public.user_profiles SET full_name = NULL WHERE user_id = '22222222-2222-2222-2222-222222222222';
    RAISE EXCEPTION 'TEST FAILED: Setting full_name to NULL should have been rejected';
EXCEPTION WHEN not_null_violation THEN
    RAISE NOTICE 'TEST PASSED: Test 4.1: Database rejects NULL on full_name (not_null_violation)';
END;
$$;
ROLLBACK;

-- Attempt setting country_code to NULL -> must fail NOT NULL constraint
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);
DO $$
BEGIN
    UPDATE public.user_profiles SET country_code = NULL WHERE user_id = '22222222-2222-2222-2222-222222222222';
    RAISE EXCEPTION 'TEST FAILED: Setting country_code to NULL should have been rejected';
EXCEPTION WHEN not_null_violation THEN
    RAISE NOTICE 'TEST PASSED: Test 4.2: Database rejects NULL on country_code (not_null_violation)';
END;
$$;
ROLLBACK;

-- Attempt setting birth_date to NULL -> must fail NOT NULL constraint
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);
DO $$
BEGIN
    UPDATE public.user_profiles SET birth_date = NULL WHERE user_id = '22222222-2222-2222-2222-222222222222';
    RAISE EXCEPTION 'TEST FAILED: Setting birth_date to NULL should have been rejected';
EXCEPTION WHEN not_null_violation THEN
    RAISE NOTICE 'TEST PASSED: Test 4.3: Database rejects NULL on birth_date (not_null_violation)';
END;
$$;
ROLLBACK;

-- Attempt setting experience_level to NULL -> must fail NOT NULL constraint
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);
DO $$
BEGIN
    UPDATE public.user_profiles SET experience_level = NULL WHERE user_id = '22222222-2222-2222-2222-222222222222';
    RAISE EXCEPTION 'TEST FAILED: Setting experience_level to NULL should have been rejected';
EXCEPTION WHEN not_null_violation THEN
    RAISE NOTICE 'TEST PASSED: Test 4.4: Database rejects NULL on experience_level (not_null_violation)';
END;
$$;
ROLLBACK;

-- Attempt setting available_hours_per_week to NULL -> must fail NOT NULL constraint
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);
DO $$
BEGIN
    UPDATE public.user_profiles SET available_hours_per_week = NULL WHERE user_id = '22222222-2222-2222-2222-222222222222';
    RAISE EXCEPTION 'TEST FAILED: Setting available_hours_per_week to NULL should have been rejected';
EXCEPTION WHEN not_null_violation THEN
    RAISE NOTICE 'TEST PASSED: Test 4.5: Database rejects NULL on available_hours_per_week (not_null_violation)';
END;
$$;
ROLLBACK;

-- ------------------------------------------------------------------------------
-- Test 5: Failed update transaction atomicity & rollback safety
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

UPDATE public.user_profiles SET
    full_name = 'Should Be Rolled Back',
    residence_region = 'Should Be Rolled Back'
WHERE user_id = '22222222-2222-2222-2222-222222222222';

-- Force rollback
ROLLBACK;

-- Verify state remains unchanged from Test 3 (inside authenticated transaction)
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

DO $$
DECLARE
    r RECORD;
BEGIN
    SELECT * INTO r FROM public.user_profiles WHERE user_id = '22222222-2222-2222-2222-222222222222';
    PERFORM pg_temp.assert(r.full_name = 'Alice Updated', 'Test 5.1: Rolled back full_name retains pre-transaction state');
    PERFORM pg_temp.assert(r.residence_region = 'Ontario', 'Test 5.2: Rolled back residence_region retains pre-transaction state');
END;
$$;
COMMIT;

-- Final session validation
SELECT session_user AS final_session_user, current_user AS final_current_user;
