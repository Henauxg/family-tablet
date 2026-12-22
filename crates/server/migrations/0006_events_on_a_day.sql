-- A message is about a day. An hour that matters is in its text.
ALTER TABLE events RENAME COLUMN time TO day;
UPDATE events SET day = date(day);
