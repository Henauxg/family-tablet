-- The version that an Android app gave last. A phone's is with its session, as the app speaks to
-- the server before it can ring.
ALTER TABLE sessions ADD COLUMN app_version TEXT;
ALTER TABLE sessions ADD COLUMN last_contact_seconds INTEGER;
ALTER TABLE tablets ADD COLUMN app_version TEXT;
