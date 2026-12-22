# Architecture

The server, the back-end, the tablet's page and calls work today. The Kotlin app is to come, and its parts of this page are the agreed plan.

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
| `link` | a page's WebSocket to the server, which notices when the connection is dead |
| `tablet` | the tablet's page: the screen, its connection to the server, and the last known state |
| `admin` | the family's back-end, whose previews are the `screen` crate |
| `server` | the API, the database, accounts and access |

The agenda is not entered apart: in the evening, the tablet lists the next days' messages.

## Security

The server holds family messages, photos and phone numbers. Everything but the empty pages needs access:

- **Family members** each have an account, made on the server's command line: no page creates one. Passwords have at least 12 characters and are hashed with Argon2id.
- **A tablet** is connected with a code that a member asks for. The code works once, within 10 minutes. The tablet reads its state and the photos, reports what it shows, calls the contacts, and can do nothing else. It never receives a phone number. A member can remove it at any time.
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

1. A touch on a contact makes the tablet's page ask the server for a token. It lets this tablet place calls for two hours, through the family's Twilio application only.
2. The page opens the call with Twilio's SDK, and gives the contact's ID.
3. Twilio asks the server which number to dial. The server checks Twilio's signature, the tablet and the contact, and answers with the number.

So the page cannot call any other number, and a removed tablet cannot call at all. Special French numbers, in 08 or with four digits, are refused as contacts. A call lasts an hour at most.
The SDK's file is kept in `crates/tablet/assets/twilio/`, as the pages load no script from another site. Only the tablet's page may reach Twilio and use the microphone.
Without a Twilio account, the tablet says that the call does not work, and the back-end says why. Only the demo pretends to call.

## Calls at night

The night screen keeps dim call buttons. They are on by default, and "Réglages" in the back-end turns them off.

## Test first

Speakerphone quality, from where the tablet's user sits: calls depend on it, and only a real tablet shows it.
