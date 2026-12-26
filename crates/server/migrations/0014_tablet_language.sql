-- The language of the tablet's screen: a code, or the tablet's own language.
ALTER TABLE settings
ADD COLUMN language TEXT NOT NULL DEFAULT 'automatic'
CHECK (language IN ('automatic', 'en', 'fr', 'de', 'es', 'it'));
-- A server that has members keeps its tablets in French.
UPDATE settings SET language = 'fr' WHERE EXISTS (SELECT 1 FROM members);
