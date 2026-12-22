# Architecture

Only the server's skeleton exists today. The rest of this page is the agreed plan.

| part | choice | why |
| --- | --- | --- |
| server | Axum on Tokio | one program serves the pages, the API and the photos |
| data | SQLite with sqlx, photos as files | no database server to run, and queries checked as the code compiles |
| tablet's screen and back-end | Dioxus 0.7, as web pages | the back-end's preview reuses the components of the tablet's screen |
| live updates | WebSocket | a message appears at once, and the tablet reports its state |
| tablet | a small Kotlin app around a web view | locks the screen, starts after a power cut, takes screenshots |
| calls | Twilio's JavaScript SDK | carries the audio, while the server only issues short-lived tokens |

## The tablet's screen is a web page

The server can change it without anyone touching the tablet.
The page must survive a Wi-Fi outage, so it keeps the clock, the photos and the agenda locally.

## Test first

Speakerphone quality, from where the tablet's user sits: calls depend on it, and only a real tablet shows it.
