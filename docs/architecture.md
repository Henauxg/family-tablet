# Architecture

The server, the back-end, the tablet's page and calls work today. The two Kotlin apps are to come, and their parts of this page are the agreed plan.

| part | choice | why |
| --- | --- | --- |
| server | Axum on Tokio | one program serves the pages, the API and the photos |
| data | SQLite with sqlx, photos as files | no database server to run, and queries checked as the code compiles |
| tablet's screen and back-end | Dioxus 0.7, as web pages | the back-end's preview reuses the components of the tablet's screen |
| live updates | WebSocket | a message appears at once, and the tablet reports its state |
| tablet | a small Kotlin app around a web view | locks the screen, starts after a power cut, takes screenshots |
| calls | WebRTC, from browser to browser | free, encrypted, with an optional picture, and the server carries no sound |
| family's phones | a small Kotlin app around the back-end | a web page cannot ring while it is closed |

## Crates

| crate | holds |
| --- | --- |
| `model` | what the server and the pages say to each other, with its rules checked as it is read |
| `screen` | the tablet's screen, as components |
| `link` | a page's WebSocket to the server, which notices when the connection is dead |
| `call` | a direct call between the tablet's page and the back-end |
| `tablet` | the tablet's page: the screen, its connection to the server, and the last known state |
| `admin` | the family's back-end, whose previews are the `screen` crate |
| `server` | the API, the database, accounts and access |

A message is about a day, and an hour that matters is in its text. The agenda is not entered apart: in the evening, the tablet lists the next days' messages.

## Security

The server holds family messages and photos. Everything but the empty pages needs access:

- **Family members** each have an account, made on the server's command line: no page creates one. Passwords have at least 12 characters and are hashed with Argon2id.
- **A tablet** is connected with a code that a member asks for. The code works once, within 10 minutes. The tablet reads its state and the photos, reports what it shows, calls the contacts, and can do nothing else. A member can remove it at any time.
- **Sessions** are random tokens in cookies that scripts cannot read and that only HTTPS carries. The database keeps only the tokens' hashes. A session lasts 90 days, and a new password ends them all.
- **Guessing** a password or a code stops after 10 attempts in 15 minutes. Someone who guesses can so keep a member from signing in for that time, but not end a session already open.
- **Other sites** cannot act through a member's browser: changes and sockets must come from the server's own pages.
- **A photo** is decoded and written again as a new JPEG, so the file on the server holds no place, no date and nothing hidden. Only members and connected tablets can load it.
- **The pages** run only the server's own scripts, and no other site can frame them.

The tablet's browser keeps the last known messages and the photos unencrypted, for outages. They are erased when the tablet learns that it was removed, the photos only over HTTPS.
The server speaks plain HTTP: a reverse proxy in front of it must provide HTTPS and pass the `Host` header on unchanged.

## The tablet's screen is a web page

The server can change it without anyone touching the tablet.
The page must survive a Wi-Fi outage, so it keeps the clock, the photos and the agenda locally. It loads each photo before its turn.
Without photos, the clock takes the whole width.

## The back-end's live view updates by itself

The tablet reports what it shows over the WebSocket, at each change and with a heartbeat every 10 seconds. The back-end draws it with the tablet's own components, so there is no refresh button.
The tablet looks for a change twice a second, and the server passes each report on at once.
The Kotlin app will also send a real screenshot at each change and every minute, which shows a problem the report cannot, such as a blank page.
After 30 seconds without a report, the back-end says the tablet is offline and since when, and keeps the last known screen.
Both sides reconnect by themselves, and the tablet then sends its whole report again. When the back-end itself loses the server, it says so, and shows nothing as live.

## Calls

Each contact has a family member's account. The tablet calls, and the family answers in the back-end.

1. A touch on a contact opens a socket to the server, which lasts as long as the call.
2. The back-end's open pages of that account ring, for 45 seconds at most. The first one to answer gets the call.
3. Through the server, the two pages exchange what WebRTC needs to connect. The sound then goes from one to the other, encrypted, and the server neither carries nor records it.
4. When either page closes its socket, the call ends.

The calls that ring are only in the server's memory: a restart ends them.

**The picture** goes from the tablet to the family only. Each call starts without it, and the family turns it on and off with a button. The tablet's screen says "Marie te voit" while the camera is on. The browser asks for the microphone and the camera as the tablet is connected. During a call, a camera that is not allowed stays off, so that no question appears in front of the tablet's user.

**What is missing for calls over the internet:** the pages connect only within one network. From a mobile network, most calls need a relay, such as Cloudflare's: the agreed plan is that the server gives both pages its address and a short-lived password as the call is answered.

[ideas.md](ideas.md) keeps what is known about calls to real phones, through Twilio.

## Calls at night

The night screen keeps dim call buttons. They are on by default, and "Réglages" in the back-end turns them off.

## Test first

Speakerphone quality, from where the tablet's user sits: calls depend on it, and only a real tablet shows it.
