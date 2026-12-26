# Architecture

The server, the back-end, the tablet's page, calls and the two Android apps exist today. The screenshots of the tablet's app are to come.

| part | choice | why |
| --- | --- | --- |
| server | Axum on Tokio | one program serves the pages, the API and the photos |
| data | SQLite with sqlx, photos as files | no database server to run, and queries checked as the code compiles |
| tablet's screen and back-end | Dioxus 0.7, as web pages | the back-end's preview reuses the components of the tablet's screen |
| live updates | WebSocket | a message appears at once, and the tablet reports its state |
| tablet | a small Kotlin app around a web view | locks the screen, starts after a power cut, takes screenshots |
| calls | WebRTC, from browser to browser | free, encrypted, with an optional picture, and the server carries no sound |
| calls between networks | Cloudflare's relay | most mobile networks let nobody connect to a phone directly |
| family's phones | a small Kotlin app around the back-end, woken by Firebase | a web page cannot ring while it is closed |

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

`android/` holds the two Kotlin apps, and what they share:

| module | holds |
| --- | --- |
| `app` | the app for the family's phones |
| `tablet` | the tablet's app |
| `shared` | the server's address: its form and its checks |

A message is about a day, and an hour that matters is in its text. The tablet shows it only between the two times that the family chooses.

## Languages

The pages and the apps are in English, French, German, Spanish and Italian. `crates/model/src/language.rs` has the list.

| what | its language |
| --- | --- |
| the back-end | the first one of the browser's list that is supported, or English |
| the phone app | the phone's, or the one that Android's settings give the app |
| the tablet's page | the one that the family chooses under **Settings** in the back-end. With "Automatic", and before the tablet is connected: the tablet's, or the one that Android's settings give the app. In a browser without the app: the browser's |
| the tablet app's own screens | the same as the page's. The page tells the app which language the family chose, and the app keeps it for the next start |

The tablet reports the language that it shows, so that the back-end's preview uses the same one.

**The texts** are in one file per language:

- the tablet's texts, and how each language writes dates and times: `crates/screen/src/texts/`
- the back-end's texts: `crates/admin/src/texts/`
- the Android apps' texts: `strings.xml`, in the `values` folders of `android/`, with English in `values/`

A text missing from a Rust file stops the build. One missing from an Android file fails `just check-phone-app`. In the Rust files, a text that takes a value, such as a name or a date, is a function, because the order of the words differs from one language to another. The Android files use placeholders, such as `%1$s`.

## Security

The server holds family messages and photos. Everything but the empty pages needs access:

- **Family members** each have an account. Only the server's command line invites someone or makes an account. A new password has at least 20 characters, with an uppercase letter, a lowercase letter, a digit and a sign or a space. The pages and the server share these rules, and the server always checks them. Passwords are hashed with Argon2id.
- **An invitation** is a link that works once, for 6 hours, until the password is chosen. A new one for the same person replaces it, and removing the person cancels it. Its code has 16 random letters and digits, after the `#` of the address: the browser does not send that part, so no server's log has it. The page sends the code to the server in the body of its requests. The answer is the same for a wrong, an old and a used code.
- **The phone app** signs in with a code of its own, which works once, and ends with the browser's session. The page's button opens the app with a code that works for 5 minutes. The downloaded file holds another, for 30 minutes: until then, whoever gets a copy of the file can sign in with it. Any page can hold such a link, and anyone can change the one in the file, so the app asks before it uses another server or leaves an account for another.
- **A tablet** is connected with a code that a member asks for. The code works once, within 10 minutes. The tablet reads its state and the photos, reports what it shows, calls the contacts, and can do nothing else. A member can remove it at any time.
- **Sessions** are random tokens in cookies that scripts cannot read and that only HTTPS carries. The database keeps only the tokens' hashes. A session lasts 90 days, or 400 on a phone with the app. A new password ends them all.
- **Guessing** a password or any of these codes stops after 10 attempts in 15 minutes. Someone who guesses can so keep a member from signing in for that time, but not end a session already open.
- **Other sites** cannot act through a member's browser: changes and sockets must come from the server's own pages.
- **A photo** is decoded and written again as a new JPEG, so the file on the server holds no place, no date and nothing hidden. Only members and connected tablets can load it. For the face of a contact, the server also keeps the whole photo, which only members can load.
- **A locked phone** that rings shows the call and nothing else of the back-end.
- **The pages** run only the server's own scripts, and no other site can frame them.

The tablet's browser keeps the last known messages and the photos unencrypted, for outages. They are erased when the tablet learns that it was removed, the photos only over HTTPS.
The server speaks plain HTTP: a reverse proxy in front of it must provide HTTPS and pass the `Host` header on unchanged.

## Invitations

The person opens the link, chooses a password, and is signed in. The page proposes a password: five words out of 7,776 and two digits, drawn in the browser, which is about 71 bits. The words are French on a page in French, and English in the other languages. Both lists are public, and the strength is in the draw. For a member who forgot theirs, the same link changes the password. The old one works until then, and the other sessions end with it.

On an Android phone, the page then gives the app. The server adds its address and the sign-in code to each copy, so Android's **Open** button, at the end of the installation, opens an app that knows both. They are beside the app's signature (`crates/server/src/apk.rs`), in a place that the signature does not cover, so the server needs no key. An update is the file without them, and the copy also holds that file's hash, to compare. The app asks for its permissions one at a time, and rings once as a trial: the server sends this ring through Firebase, as for a call, 10 seconds after the app asks. An iPhone or a computer has no app, so the page says that calls ring only while it is open.

The link starts with the server's public address, a setting that nothing else needs.

## The tablet's screen is a web page

The server can change it without anyone touching the tablet.
The page must survive a Wi-Fi outage, so it keeps the clock, the photos and the messages locally. It loads each photo before its turn.
Without photos, the clock takes the whole width.

## The tablet's app keeps the page on screen

[tablet.md](tablet.md) says how to set it up.

- **It locks the tablet** when the family makes it the device owner: no status bar, no other app, no lock screen. Without that, it is the home app, in full screen.
- **It starts with the tablet**, because Android opens the home app after a restart and after an update.
- **It looks at the page every 30 seconds**, and loads it again when it is blank or no longer answers, as after an error. When the server does not answer, it loads the page from the web view's cache. The page then shows the clock, and connects again by itself. The server tells browsers to keep the page's files for good, as their names change with their content: a tablet that wrote them again at each load could lose one in a power cut.
- **It loads the page again each night at 4 o'clock**, for the server's new version, but not during a call or without the server.
- **It answers for the microphone and the camera.** It holds both permissions, and gives them to the server's page only. A web view does not tell the page that the camera is allowed, so the page finds the app's object, `familyTabletApp`, and knows that no question can appear.

## The back-end's live view updates by itself

The tablet reports what it shows over the WebSocket, at each change and with a heartbeat every 10 seconds. The back-end draws it with the tablet's own components, so there is no refresh button.
The tablet looks for a change twice a second, and the server passes each report on at once.
The Kotlin app will also send a real screenshot at each change and every minute, which shows a problem the report cannot, such as a blank page.
After 30 seconds without a report, the back-end says the tablet is offline and since when, and keeps the last known screen.
Both sides reconnect by themselves, and the tablet then sends its whole report again. When the back-end itself loses the server, it says so, and shows nothing as live.

## Calls

Each contact has a family member's account. The tablet calls, and the family answers on a phone or in the back-end. [calls.md](calls.md) says how to set up the two services that this needs.

1. A touch on a contact opens a socket to the server, which lasts as long as the call.
2. The account's phones and open back-end pages ring, for 45 seconds at most. The first one to answer gets the call, and the others stop.
3. Through the server, the two pages exchange what WebRTC needs to connect. The sound then goes from one to the other, encrypted, and the server neither carries nor records it.
   When they cannot reach each other, it goes through the relay, still encrypted. The server gives both pages a password for it as the call is answered, which ends after 3 hours. It makes 40 a day at most, because the relay is billed past its free allowance.
4. When either page closes its socket, the call ends. Once the family has answered, the tablet shows no button for it, so that a touch by mistake does not end the call. The back-end's **Settings** can give the button back, also during a call. The call also ends by itself when the connection is lost.

The calls that ring are only in the server's memory: a restart ends them.

**The picture** goes from the tablet to the family only. Each call starts without it, and the family turns it on and off with a button. The tablet's screen says "Marie can see you" while the camera is on. Android asks for the microphone and the camera at the first setup, or the browser does as the tablet is connected. During a call, a camera that is not allowed stays off, so that no question appears in front of the tablet's user.

**On a phone,** the server sends an urgent message through Firebase, with the numbers of the call and of the tablet, and no name. The app rings, over the lock screen when the phone is locked. It then opens the back-end at `/?appel=<number>`, a page that answers this call and shows nothing else.
The app is the same for every family: it asks for the server's address, and the server gives it the Firebase project. Firebase forgets a message after 45 seconds, so that a phone never rings for a call that is over.
While the app is in front, its page rings and the phone does not.

**The app's updates** come from the family's server, because the app is not on the Play Store. Once a day, the app compares its own file with the server's, and installs the new one. Android takes it only when the same key signed both.

**The apps' versions.** Both apps name their version in the `User-Agent` of each request. The server keeps the last one of each phone and tablet, and when each phone last spoke to it, to within ten minutes. The back-end lists the devices under **Settings**, then **Advanced**, and says which apps are up to date: those of the server's own version, or a later one. The daily search for an update counts too, so the list is right even when nobody opens the app. A phone app that gives no version is older than 0.2.2. A phone that is in use but still behind five days after the date of the server's app file needs someone to update it, and the list says how. One that has been silent for two days can be removed there, which signs it out. The server refuses to remove a phone in use.

The server can refuse the phone apps before a given version (`crates/server/src/app.rs`). It refuses none today. A refused app gets the status 426 everywhere, except to download the update and to sign out, and shows a button that updates it. An app from before that button shows how to update from the browser. The tablet's app is never refused, since someone must come with a computer to update it.

**The history** is in the database: when each call rang, the tablet, the contact, how it ended and how long it lasted. The server keeps it for a year, and the back-end shows the last 50 calls. Which way the sound went is only in the server's log.

[ideas.md](ideas.md) keeps what is known about calls to real phones, through Twilio.

## Calls at night

The night screen keeps dim call buttons. They are on by default, and "Settings" in the back-end turns them off.

## Test first

Speakerphone quality, from where the tablet's user sits: calls depend on it, and only a real tablet shows it.
