-- Times are compared as text, so all must have the same form: `2026-12-24T07:00:00`.
UPDATE events
SET appears_at = replace(appears_at, ' ', 'T'), disappears_at = replace(disappears_at, ' ', 'T');
