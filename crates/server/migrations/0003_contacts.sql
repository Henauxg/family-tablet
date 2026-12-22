ALTER TABLE tablets ADD COLUMN name TEXT;

-- The version of a face counts the photos the contact had: 0 is none.
CREATE TABLE contacts (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    name TEXT NOT NULL,
    phone TEXT NOT NULL,
    face_version INTEGER NOT NULL DEFAULT 0,
    face_file_name TEXT UNIQUE
) STRICT;
