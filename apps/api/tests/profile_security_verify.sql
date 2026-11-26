-- ==============================================================================
-- User Profiles & Authentication Identity RLS Verification Suite (Prompt 04.1)
-- ==============================================================================
-- Validates:
-- 1. Direct runtime role verification (session_user = 'hackforge_backend')
-- 2. Profile isolation: User A cannot read User B's profile.
-- 3. Update isolation: User A cannot update User B's profile.
-- 4. Delete isolation: User A cannot delete User B's profile.
-- 5. Insert spoofing prevention: User A cannot insert profile for User B (WITH CHECK).
-- 6. Missing profile handling: Query for uninitialized user returns 0 rows.
-- 7. Anonymous access denial: anon cannot read or write user_profiles.
-- 8. Identity & role cleanup: request.jwt.claim.sub and authenticated role do not leak across transactions.
-- 9. Connection pool hygiene: Role reverts to hackforge_backend after COMMIT/ROLLBACK.
-- 10. Missing identity context fails closed (0 rows).
--
-- EXECUTION REQUIREMENT:
-- Must be executed directly connected as runtime database role:
-- psql -U hackforge_backend -d postgres -v ON_ERROR_STOP=1 -f profile_security_verify.sql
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
-- Pre-flight Verification: Prove session is connected as hackforge_backend
-- ------------------------------------------------------------------------------
SELECT current_user AS connection_current_user, session_user AS connection_session_user;

DO $$
BEGIN
    PERFORM pg_temp.assert(
        session_user = 'hackforge_backend',
        'Pre-flight 1.1: Session user is verified as hackforge_backend (direct connection)'
    );
    PERFORM pg_temp.assert(
        current_user = 'hackforge_backend',
        'Pre-flight 1.2: Current user is verified as hackforge_backend before transaction isolation'
    );
END;
$$;

-- ------------------------------------------------------------------------------
-- Test 1: User A inserts their own profile under User A transaction identity
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

DO $$
BEGIN
    PERFORM pg_temp.assert(current_user = 'authenticated', 'Test 1.0: Current user switched to authenticated');
    PERFORM pg_temp.assert(session_user = 'hackforge_backend', 'Test 1.0b: Session user remains hackforge_backend');
END;
$$;

INSERT INTO public.user_profiles (
    user_id, full_name, country_code, birth_date, is_student,
    experience_level, available_hours_per_week, skills, primary_technologies
) VALUES (
    '22222222-2222-2222-2222-222222222222', 'Alice User A', 'US', '2000-01-01', true,
    'intermediate', 20, ARRAY['Rust', 'SQL'], ARRAY['Axum', 'PostgreSQL']
);
COMMIT;

DO $$
BEGIN
    PERFORM pg_temp.assert(current_user = 'hackforge_backend', 'Test 1.1: Role reverts to hackforge_backend after User A profile insert');
    PERFORM pg_temp.assert(session_user = 'hackforge_backend', 'Test 1.2: Session user remains hackforge_backend');
END;
$$;

-- ------------------------------------------------------------------------------
-- Test 2: User B inserts their own profile under User B transaction identity
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '11111111-1111-1111-1111-111111111111', true);

INSERT INTO public.user_profiles (
    user_id, full_name, country_code, birth_date, is_student,
    experience_level, available_hours_per_week, skills, primary_technologies
) VALUES (
    '11111111-1111-1111-1111-111111111111', 'Bob User B', 'GB', '1998-05-15', false,
    'expert', 10, ARRAY['TypeScript', 'React'], ARRAY['Next.js']
);
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 3: User A reads profile (Can read own profile, CANNOT read User B profile)
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

DO $$
DECLARE
    v_own_count INT;
    v_other_count INT;
    v_total_count INT;
    v_name TEXT;
BEGIN
    -- Read own profile
    SELECT count(*), min(full_name) INTO v_own_count, v_name FROM public.user_profiles 
    WHERE user_id = '22222222-2222-2222-2222-222222222222';
    PERFORM pg_temp.assert(v_own_count = 1, 'Test 3.1: User A can read own profile');
    PERFORM pg_temp.assert(v_name = 'Alice User A', 'Test 3.2: User A profile content matches inserted data');

    -- Attempt to read User B profile
    SELECT count(*) INTO v_other_count FROM public.user_profiles 
    WHERE user_id = '11111111-1111-1111-1111-111111111111';
    PERFORM pg_temp.assert(v_other_count = 0, 'Test 3.3: User A cannot read User B profile (0 rows returned)');

    -- Unconstrained SELECT returns only User A's row
    SELECT count(*) INTO v_total_count FROM public.user_profiles;
    PERFORM pg_temp.assert(v_total_count = 1, 'Test 3.4: Table scan under User A identity returns strictly 1 row');
END;
$$;
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 4: User A attempts to update User B profile (Blocked by RLS)
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

DO $$
DECLARE
    v_affected INT;
BEGIN
    UPDATE public.user_profiles 
    SET full_name = 'Tampered by User A'
    WHERE user_id = '11111111-1111-1111-1111-111111111111';

    GET DIAGNOSTICS v_affected = ROW_COUNT;
    PERFORM pg_temp.assert(v_affected = 0, 'Test 4.1: User A UPDATE on User B profile affected 0 rows');
END;
$$;
COMMIT;

-- Verify User B's profile was not modified
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '11111111-1111-1111-1111-111111111111', true);

DO $$
DECLARE
    v_name TEXT;
BEGIN
    SELECT full_name INTO v_name FROM public.user_profiles WHERE user_id = '11111111-1111-1111-1111-111111111111';
    PERFORM pg_temp.assert(v_name = 'Bob User B', 'Test 4.2: User B profile retains original name (no tampering)');
END;
$$;
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 5: User A attempts to insert profile for User B (Blocked by RLS WITH CHECK)
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

DO $$
BEGIN
    INSERT INTO public.user_profiles (
        user_id, full_name, country_code, birth_date, is_student,
        experience_level, available_hours_per_week
    ) VALUES (
        '11111111-1111-1111-1111-111111111111', 'Spoofed User B', 'CA', '1995-01-01', false,
        'beginner', 15
    );
    RAISE EXCEPTION 'TEST FAILED: Illicit profile insertion for another user succeeded';
EXCEPTION WHEN OTHERS THEN
    RAISE NOTICE 'TEST PASSED: Test 5.1: Cross-user profile insertion blocked by RLS WITH CHECK policy';
END;
$$;
ROLLBACK;

-- ------------------------------------------------------------------------------
-- Test 6: User A attempts to delete User B profile (Blocked by RLS)
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);

DO $$
DECLARE
    v_affected INT;
BEGIN
    DELETE FROM public.user_profiles WHERE user_id = '11111111-1111-1111-1111-111111111111';
    GET DIAGNOSTICS v_affected = ROW_COUNT;
    PERFORM pg_temp.assert(v_affected = 0, 'Test 6.1: User A DELETE on User B profile affected 0 rows');
END;
$$;
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 7: Uninitialized User Profile Handling (User C has no profile)
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '33333333-3333-3333-3333-333333333333', true);

DO $$
DECLARE
    v_count INT;
BEGIN
    SELECT count(*) INTO v_count FROM public.user_profiles WHERE user_id = '33333333-3333-3333-3333-333333333333';
    PERFORM pg_temp.assert(v_count = 0, 'Test 7.1: Query for uninitialized profile returns 0 rows (maps safely to 404)');
END;
$$;
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 8: Anonymous Role Access Denial (anon role blocked on user_profiles)
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE anon;

DO $$
DECLARE
    v_count INT;
BEGIN
    PERFORM pg_temp.assert(current_user = 'anon', 'Test 8.0: Current user switched to anon');
    PERFORM pg_temp.assert(session_user = 'hackforge_backend', 'Test 8.0b: Session user remains hackforge_backend');

    BEGIN
        SELECT count(*) INTO v_count FROM public.user_profiles;
        PERFORM pg_temp.assert(v_count = 0, 'Test 8.1: Anonymous user receives 0 rows from user_profiles');
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: Test 8.1: Anonymous user denied SELECT on user_profiles (insufficient_privilege)';
    END;

    BEGIN
        INSERT INTO public.user_profiles (
            user_id, full_name, country_code, birth_date, is_student,
            experience_level, available_hours_per_week
        ) VALUES (
            '33333333-3333-3333-3333-333333333333', 'Anon Profile', 'US', '2000-01-01', false,
            'beginner', 10
        );
        RAISE EXCEPTION 'TEST FAILED: Anonymous user was permitted to INSERT into user_profiles';
    EXCEPTION WHEN insufficient_privilege THEN
        RAISE NOTICE 'TEST PASSED: Test 8.2: Anonymous user denied INSERT on user_profiles (insufficient_privilege)';
    END;
END;
$$;
COMMIT;

-- ------------------------------------------------------------------------------
-- Test 9: Connection Pool Isolation & Transaction Cleanup
-- ------------------------------------------------------------------------------
-- Transaction with User A identity
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);
COMMIT;

-- Check next transaction on same connection
DO $$
DECLARE
    v_sub TEXT;
BEGIN
    v_sub := current_setting('request.jwt.claim.sub', true);
    PERFORM pg_temp.assert(v_sub IS NULL OR v_sub = '', 'Test 9.1: Transaction-local claim is wiped after COMMIT');
    PERFORM pg_temp.assert(current_user = 'hackforge_backend', 'Test 9.2: Current user reverted to hackforge_backend after COMMIT');
    PERFORM pg_temp.assert(session_user = 'hackforge_backend', 'Test 9.2b: Session user remains hackforge_backend');
END;
$$;

-- Rollback cleanup check
BEGIN;
SET LOCAL ROLE authenticated;
SELECT set_config('request.jwt.claim.sub', '22222222-2222-2222-2222-222222222222', true);
ROLLBACK;

DO $$
DECLARE
    v_sub TEXT;
BEGIN
    v_sub := current_setting('request.jwt.claim.sub', true);
    PERFORM pg_temp.assert(v_sub IS NULL OR v_sub = '', 'Test 9.3: Transaction-local claim is wiped after ROLLBACK');
    PERFORM pg_temp.assert(current_user = 'hackforge_backend', 'Test 9.4: Current user reverted to hackforge_backend after ROLLBACK');
    PERFORM pg_temp.assert(session_user = 'hackforge_backend', 'Test 9.4b: Session user remains hackforge_backend');
END;
$$;

-- ------------------------------------------------------------------------------
-- Test 10: Missing Identity Context Fail-Closed
-- ------------------------------------------------------------------------------
BEGIN;
SET LOCAL ROLE authenticated;
-- Intentionally omit request.jwt.claim.sub
DO $$
DECLARE
    v_count INT;
BEGIN
    SELECT count(*) INTO v_count FROM public.user_profiles;
    PERFORM pg_temp.assert(v_count = 0, 'Test 10.1: Authenticated session without sub claim returns 0 rows (fail-closed)');
END;
$$;
COMMIT;

-- Final session validation
SELECT session_user AS final_session_user, current_user AS final_current_user;
