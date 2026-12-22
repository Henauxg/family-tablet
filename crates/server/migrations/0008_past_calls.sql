-- The names are those of the time of the call: it stays when a contact or a tablet is removed.
CREATE TABLE past_calls (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    tablet_id INTEGER NOT NULL,
    tablet_name TEXT,
    contact_name TEXT NOT NULL,
    rang_at_seconds INTEGER NOT NULL,
    -- How long the two sides talked. NULL when they did not.
    talk_seconds INTEGER,
    ending TEXT NOT NULL
) STRICT;
