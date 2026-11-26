-- ==============================================================================
-- Migration 0001: Roles, Schemas, and Extensions
-- ==============================================================================
-- Sets up cryptographic extensions, authentication stubs for compatibility,
-- helper functions for transaction-local user identity, and role grants.
-- ==============================================================================

-- 1. Required extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- 2. Auth schema compatibility stub (for vanilla PostgreSQL / local testing)
-- In Supabase production environments, auth.users is managed by GoTrue.
CREATE SCHEMA IF NOT EXISTS auth;

CREATE TABLE IF NOT EXISTS auth.users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email TEXT UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3. Dedicated application database roles
-- Ensures anon and authenticated roles exist (standard in Supabase, stubbed here for vanilla PostgreSQL)
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'anon') THEN
        CREATE ROLE anon NOLOGIN;
    END IF;

    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'authenticated') THEN
        CREATE ROLE authenticated NOLOGIN;
    END IF;

    -- Dedicated non-privileged backend login role for Rust Axum
    -- Created with NOLOGIN and no committed placeholder password.
    -- LOGIN capability and password must be provisioned out-of-band via administrative IaC / vault.
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'hackforge_backend') THEN
        CREATE ROLE hackforge_backend WITH NOLOGIN
            NOSUPERUSER
            NOBYPASSRLS
            NOCREATEDB
            NOCREATEROLE
            NOINHERIT;
    END IF;
END
$$;

-- Allow hackforge_backend to assume authenticated and anon roles within transactions
GRANT authenticated TO hackforge_backend;
GRANT anon TO hackforge_backend;

-- 4. Transaction-local identity resolution function
-- Extracts the verified user UUID from the transaction-local setting 'request.jwt.claim.sub'.
-- If the setting is missing, empty, or unparseable, returns NULL (fail-closed).
CREATE OR REPLACE FUNCTION public.current_user_id() RETURNS UUID AS $$
BEGIN
    RETURN NULLIF(current_setting('request.jwt.claim.sub', true), '')::UUID;
EXCEPTION WHEN OTHERS THEN
    RETURN NULL;
END;
$$ LANGUAGE plpgsql STABLE SECURITY DEFINER;

-- Minimum schema usage grants
GRANT USAGE ON SCHEMA public TO hackforge_backend, authenticated, anon;
GRANT USAGE ON SCHEMA auth TO hackforge_backend, authenticated;
GRANT SELECT ON auth.users TO hackforge_backend, authenticated;
