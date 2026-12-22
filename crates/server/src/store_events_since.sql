SELECT
    id,
    author,
    text,
    time AS "time: NaiveDateTime",
    appears_at AS "appears_at: NaiveDateTime",
    disappears_at AS "disappears_at: NaiveDateTime"
FROM events
WHERE MAX(time, disappears_at) >= $1
ORDER BY time, id
