# Architecture

Messages, the agenda, accounts and tablets work today. Photos and contacts are made up, calls are simulated, and the live view and the Kotlin app are to come. The rest of this page is the agreed plan.

| part | choice | why |
| --- | --- | --- |
| server | Axum on Tokio | one program serves the pages, the API and the photos |
| data | SQLite with sqlx, photos as files | no database server to run, and queries checked as the code compiles |
| tablet's screen and back-end | Dioxus 0.7, as web pages | the back-end's preview reuses the components of the tablet's screen |
| live updates | WebSocket | a message appears at once, and the tablet reports its state |
| tablet | a small Kotlin app around a web view | locks the screen, starts after a power cut, takes screenshots |
| calls | Twilio's JavaScript SDK | carries the audio, while the server only issues short-lived tokens |

## Crates

| crate | holds |
| --- | --- |
| `model` | what the server and the pages say to each other, with its rules checked as it is read |
| `screen` | the tablet's screen, as components |
| `tablet` | the tablet's page: the screen, its connection to the server, and the last known state |
| `admin` | the family's back-end, whose preview is the `screen` crate |
| `server` | the API, the database, accounts and access |

The agenda is not entered apart: in the evening, the tablet lists the next days' messages.

## Security

The server holds family messages, and later photos and phone numbers. Everything but the empty pages needs access:

- **Family members** each have an account, made on the server's command line: no page creates one. Passwords have at least 12 characters and are hashed with Argon2id.
- **A tablet** is connected with a code that a member asks for. The code works once, within 10 minutes. The tablet reads its state and nothing else, and a member can remove it at any time.
- **Sessions** are random tokens in cookies that scripts cannot read and that only HTTPS carries. The database keeps only the tokens' hashes. A session lasts 90 days, and a new password ends them all.
- **Guessing** a password or a code stops after 10 attempts in 15 minutes. Someone who guesses can so keep a member from signing in for that time, but not end a session already open.
- **Other sites** cannot act through a member's browser: changes and sockets must come from the server's own pages.
- **The pages** run only the server's own scripts, and no other site can frame them.

The tablet's browser keeps the last known messages unencrypted, for outages. They are erased when the tablet learns that it was removed.
The server speaks plain HTTP: a reverse proxy in front of it must provide HTTPS and pass the `Host` header on unchanged.

## The tablet's screen is a web page

The server can change it without anyone touching the tablet.
The page must survive a Wi-Fi outage, so it keeps the clock, the photos and the agenda locally.

## The back-end's live view updates by itself

The tablet reports what it shows over the WebSocket, at each change and with a heartbeat every 10 seconds. The back-end draws it with the tablet's own components, so there is no refresh button.
The Kotlin app also sends a real screenshot at each change and every minute, which shows a problem the report cannot, such as a blank page.
After 30 seconds without a heartbeat, the back-end says the tablet is offline and since when, and keeps the last known screen.
Both sides reconnect by themselves, and the tablet then sends its whole state again.

## Calls at night

The night screen keeps dim call buttons. They are on by default, and a back-end setting turns them off.

## Test first

Speakerphone quality, from where the tablet's user sits: calls depend on it, and only a real tablet shows it.
