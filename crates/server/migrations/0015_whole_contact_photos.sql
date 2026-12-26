-- The whole photo that the face comes from, and the part of it that the face shows.
ALTER TABLE contacts ADD COLUMN photo_file_name TEXT;
ALTER TABLE contacts ADD COLUMN face_left INTEGER NOT NULL DEFAULT 500;
ALTER TABLE contacts ADD COLUMN face_top INTEGER NOT NULL DEFAULT 500;
ALTER TABLE contacts ADD COLUMN face_zoom INTEGER NOT NULL DEFAULT 100;
