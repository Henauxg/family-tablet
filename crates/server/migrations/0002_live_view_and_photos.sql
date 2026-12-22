-- What each tablet showed last, as JSON.
ALTER TABLE tablets ADD COLUMN report TEXT;
ALTER TABLE tablets ADD COLUMN reported_at_seconds INTEGER;

CREATE TABLE photos (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    file_name TEXT NOT NULL UNIQUE,
    caption TEXT NOT NULL
) STRICT;

CREATE TABLE settings (
    id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
    photo_interval_seconds INTEGER NOT NULL,
    night_calls INTEGER NOT NULL CHECK (night_calls IN (0, 1))
) STRICT;
INSERT INTO settings (id, photo_interval_seconds, night_calls) VALUES (1, 300, 1);
