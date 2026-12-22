SELECT
    id,
    author,
    text,
    day AS "day: NaiveDate",
    appears_at AS "appears_at: NaiveDateTime",
    disappears_at AS "disappears_at: NaiveDateTime"
FROM events
WHERE MAX(day, disappears_at) >= $1
ORDER BY day, appears_at, id
