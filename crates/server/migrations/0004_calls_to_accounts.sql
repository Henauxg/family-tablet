-- A contact is called on their account's pages, or on a phone. SQLite cannot make a column
-- optional in place. The IDs already given stay used, as a browser keeps a face by its contact's ID.
CREATE TABLE new_contacts (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    name TEXT NOT NULL,
    member_id INTEGER REFERENCES members (id) ON DELETE SET NULL,
    phone TEXT,
    face_version INTEGER NOT NULL DEFAULT 0,
    face_file_name TEXT UNIQUE
) STRICT;
INSERT INTO new_contacts (id, name, phone, face_version, face_file_name)
SELECT id, name, phone, face_version, face_file_name FROM contacts;
DELETE FROM sqlite_sequence WHERE name = 'new_contacts';
INSERT INTO sqlite_sequence (name, seq)
SELECT 'new_contacts', seq FROM sqlite_sequence WHERE name = 'contacts';
DROP TABLE contacts;
ALTER TABLE new_contacts RENAME TO contacts;

ALTER TABLE settings ADD COLUMN call_camera INTEGER NOT NULL DEFAULT 0 CHECK (call_camera IN (0, 1));
