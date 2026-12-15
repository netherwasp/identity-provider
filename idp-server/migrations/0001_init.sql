BEGIN;
CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- SHARED HELPER =======================================
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.update_at = now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;
-- =====================================================

-- CLIENTS =============================================
CREATE TABLE clients (
    client_id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    client_name            TEXT NOT NULL UNIQUE,
    client_secret          TEXT NOT NULL
);
-- =====================================================


-- AUTH USERS ==========================================
CREATE TABLE auth_users (
    user_id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username             TEXT NOT NULL,
    pass_hash            TEXT NOT NULL
);
-- =====================================================

-- USER PROFILE ========================================
CREATE TABLE user_profile (
    user_id              UUID NOT NULL REFERENCES auth_users(user_id) ON DELETE CASCADE,
    email                TEXT NOT NULL,
    email_verified       BOOLEAN NOT NULL DEFAULT FALSE,
    given_name           TEXT NOT NULL,
    family_name          TEXT NOT NULL,
    contact              TEXT
);
CREATE UNIQUE INDEX users_email_lower_idx ON user_profile (lower(email));
-- =====================================================


-- SESSIONS ============================================
CREATE TABLE sessions (
    sessions_id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id              UUID NOT NULL REFERENCES auth_users(user_id) ON DELETE CASCADE,
    refresh_token        TEXT NOT NULL UNIQUE,
    expires_at           TIMESTAMPTZ NOT NULL,
    revoked_at           TIMESTAMPTZ,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX sessions_user_id_idx ON sessions (user_id);
CREATE INDEX sessions_expires_at_idx ON sessions (expires_at);
-- =====================================================

COMMIT;
