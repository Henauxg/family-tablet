SELECT
    id,
    author,
    text,
    day AS "day: Date",
    appears_at AS "appears_at: DateTime",
    disappears_at AS "disappears_at: DateTime"
FROM events
WHERE MAX(day, disappears_at) >= $1
ORDER BY day, appears_at, id
