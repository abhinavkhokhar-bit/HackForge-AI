-- ==============================================================================
-- HackForge AI: Profile Test Administrative Setup Script
-- ==============================================================================
-- Must be executed by database administrator (e.g., -U postgres)
-- Provisions test fixtures, auth.users entries, and enables test login for hackforge_backend.
-- ==============================================================================

\set ON_ERROR_STOP on

-- Ensure test users exist in auth.users
INSERT INTO auth.users (id, email) VALUES 
    ('11111111-1111-1111-1111-111111111111', 'user_b@hackforge.dev'),
    ('22222222-2222-2222-2222-222222222222', 'user_a@hackforge.dev'),
    ('33333333-3333-3333-3333-333333333333', 'user_c_new@hackforge.dev')
ON CONFLICT (id) DO NOTHING;

-- Clean existing profile rows for test repeatability
DELETE FROM public.user_profiles WHERE user_id IN (
    '11111111-1111-1111-1111-111111111111',
    '22222222-2222-2222-2222-222222222222',
    '33333333-3333-3333-3333-333333333333'
);

-- Provision ephemeral LOGIN password for hackforge_backend test execution
ALTER ROLE hackforge_backend WITH LOGIN PASSWORD 'test_ephemeral_vault_secret_2026';

SELECT 'ADMINISTRATIVE SETUP COMPLETE' AS status;
