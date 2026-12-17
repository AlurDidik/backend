-- Add remember_me column to auth_schema.user_sessions
ALTER TABLE auth_schema.user_sessions
    ADD COLUMN IF NOT EXISTS remember_me BOOLEAN NOT NULL DEFAULT FALSE;
