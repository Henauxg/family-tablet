-- A call to a contact rings on the pages of the member's account.
DROP TABLE contacts;
CREATE TABLE contacts (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    name TEXT NOT NULL,
    member_id INTEGER NOT NULL REFERENCES members (id) ON DELETE CASCADE,
    -- Counts the photos the contact had: 0 is none.
    face_version INTEGER NOT NULL DEFAULT 0,
    face_file_name TEXT UNIQUE
) STRICT;

-- The camera is turned on during a call.
ALTER TABLE settings DROP COLUMN call_camera;
