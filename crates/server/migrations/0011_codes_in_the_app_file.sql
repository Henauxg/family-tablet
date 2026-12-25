-- A session has one code for each way to the app, so that a new one leaves the other alone. The
-- codes before this change worked for 5 minutes only.
DROP TABLE sign_in_codes;
CREATE TABLE sign_in_codes (
    session_token_hash BLOB NOT NULL REFERENCES sessions (token_hash) ON DELETE CASCADE,
    is_in_file INTEGER NOT NULL,
    code_hash BLOB NOT NULL UNIQUE,
    expires_at_seconds INTEGER NOT NULL,
    PRIMARY KEY (session_token_hash, is_in_file)
) STRICT;
