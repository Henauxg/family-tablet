CREATE TABLE members (
    id INTEGER PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE,
    password_hash TEXT NOT NULL
) STRICT;

-- Tokens and codes are stored hashed, so a copy of the database opens nothing.
-- Times in seconds are Unix times.
CREATE TABLE sessions (
    token_hash BLOB PRIMARY KEY NOT NULL,
    member_id INTEGER NOT NULL REFERENCES members (id) ON DELETE CASCADE,
    expires_at_seconds INTEGER NOT NULL
) STRICT;

CREATE TABLE tablets (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    token_hash BLOB NOT NULL UNIQUE,
    paired_at_seconds INTEGER NOT NULL
) STRICT;

CREATE TABLE pairing_codes (
    code_hash BLOB PRIMARY KEY NOT NULL,
    expires_at_seconds INTEGER NOT NULL
) STRICT;

-- Its times are the tablet's local time.
CREATE TABLE events (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    author TEXT NOT NULL,
    text TEXT NOT NULL,
    time TEXT NOT NULL,
    appears_at TEXT NOT NULL,
    disappears_at TEXT NOT NULL
) STRICT;
