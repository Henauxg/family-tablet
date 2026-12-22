-- The phones to wake when a call rings. Signing out, or losing the account, forgets the phone.
CREATE TABLE phones (
    session_token_hash BLOB PRIMARY KEY NOT NULL REFERENCES sessions (token_hash) ON DELETE CASCADE,
    installation_id TEXT NOT NULL UNIQUE
) STRICT;
