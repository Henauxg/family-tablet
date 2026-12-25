-- A new invitation replaces the one before for the same name. The account may not exist yet.
CREATE TABLE invitations (
    name TEXT PRIMARY KEY NOT NULL COLLATE NOCASE,
    code_hash BLOB NOT NULL UNIQUE,
    adds_contact INTEGER NOT NULL,
    expires_at_seconds INTEGER NOT NULL
) STRICT;

-- Opens the phone app as the member of a session. The code goes when that session ends.
CREATE TABLE sign_in_codes (
    session_token_hash BLOB PRIMARY KEY NOT NULL REFERENCES sessions (token_hash) ON DELETE CASCADE,
    code_hash BLOB NOT NULL UNIQUE,
    expires_at_seconds INTEGER NOT NULL
) STRICT;
