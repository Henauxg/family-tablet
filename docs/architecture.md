# Architecture

Everything on this page exists today, except the screenshots that the tablet's app will send.

| part | choice | why |
| --- | --- | --- |
| server | Axum on Tokio | one program serves the pages, the API and the photos |
| data | SQLite with sqlx, photos as files | no database server to run, and queries checked as the code compiles |
| tablet's screen and back-end | Dioxus 0.7, as web pages | the back-end's preview reuses the components of the tablet's screen |
| live updates | WebSocket | a message appears at once, and the tablet reports its state |
| tablet | a small Kotlin app around a web view | locks the screen, starts after a power cut, and will send screenshots |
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

A message is about a day. If an hour matters, the family writes it in the text. The tablet shows the message only between the two times that the family chooses.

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

The server holds family messages and photos. Anyone can load the pages, which are empty without access. Everything else needs access:

- **Family members** each have an account. Only the server's command line invites someone or makes an account. A new password has at least 20 characters, with an uppercase letter, a lowercase letter, a digit and a sign or a space. The pages and the server share these rules, and the server always checks them. Passwords are hashed with Argon2id.
- **An invitation** is a link that works once, for 6 hours, until the password is chosen. A new one for the same person replaces it, and removing the person cancels it. Its code has 16 random letters and digits, after the `#` of the address. The browser does not send that part of an address, so the code is in no server's log. The page sends the code to the server in the body of its requests. The server gives the same answer for a wrong, an old and a used code.
- **The phone app** signs in with a code of its own, which works once, and ends with the browser's session. The page's button opens the app with a link whose code works for 5 minutes. The downloaded file holds another link, whose code works for 30 minutes. During that time, anyone who gets a copy of the file can sign in with it. Any page can hold such a link, and anyone can change the one in the file. For this reason, the app asks before it uses another server or changes to another account.
- **A tablet** is connected with a code that a member asks for. The code works once, within 10 minutes. The tablet reads its state and the photos, reports what it shows, calls the contacts, and can do nothing else. A member can remove it at any time.
- **Sessions** are random tokens in cookies that scripts cannot read and that only HTTPS carries. The database keeps only the tokens' hashes. A session lasts 90 days, or 400 on a phone with the app. A new password ends them all.
- **Guessing** a password or any of these codes stops after 10 attempts in 15 minutes. Someone who guesses can therefore keep a member from signing in for that time. They cannot end a session that is already open.
- **Other sites** cannot act through a member's browser, because the server accepts changes and sockets only from its own pages.
- **A photo** is decoded and written again as a new JPEG, so the file on the server holds no location, no date and no other hidden data. Only members and connected tablets can load it. For the face of a contact, the server also keeps the whole photo, which only members can load.
- **A locked phone** that rings shows the call and nothing else of the back-end.
- **The pages** run only the server's own scripts, and no other site can frame them.

The tablet's browser keeps the last known messages and the photos unencrypted, for outages. The page erases them when it learns that the family removed the tablet. The photos are erased only over HTTPS.

The server uses plain HTTP. A reverse proxy in front of it must provide HTTPS and pass the `Host` header on unchanged, as described in [hosting.md](hosting.md#https).

## Invitations

The person opens the link, chooses a password, and is signed in. For a member who forgot their password, the same link changes it. The old password works until then, and the member's other sessions end with it.

The page proposes a password, which the browser draws at random: five words out of 7,776 and two digits, which is about 71 bits. The words are French on a page in French, and English in the other languages. Both lists are public. This does not make the password weaker, because its strength comes from the random draw.

On an Android phone, the page then gives the app. The server adds its address and the sign-in code to each copy of the file. When the person touches Android's **Open** button at the end of the installation, the app already has both.

The server writes them beside the app's signature (`crates/server/src/apk.rs`), in a place that the signature does not cover, so the server does not need the signing key. The file for an update does not hold them. The copy also holds the hash of the file without them, so that the app can compare its version with the server's.

The app asks for its permissions one at a time, then rings once as a trial. The server sends this ring through Firebase, as for a call, 10 seconds after the app asks. There is no app for an iPhone or a computer, so the page says there that calls ring only while it is open.

The link starts with the server's public address (`FAMILY_TABLET_PUBLIC_URL`). Nothing else needs this setting.

## The tablet's screen is a web page

A new version of the server can change the screen without anyone touching the tablet. The page must keep working during a Wi-Fi outage, so it keeps the clock, the photos and the messages locally. It loads each photo before its turn. Without photos, the clock takes the whole width.

## The tablet's app keeps the page on screen

[tablet.md](tablet.md) says how to set it up.

- **It locks the tablet** when the family makes it the device owner. The tablet then shows no status bar, no other app and no lock screen. Without that, the app is only the home app, in full screen.
- **It starts with the tablet**, because Android opens the home app after a restart and after an update.
- **It looks at the page every 30 seconds**, and loads it again when it is blank or no longer answers, as after an error. When the server does not answer, it loads the page from the web view's cache. The page then shows the clock, and connects again by itself. The server tells browsers to keep the page's files for a year, because their names change with their content. If the tablet wrote them again at each load, a power cut could make it lose one.
- **It loads the page again each night at 4 o'clock**, for the server's new version, but not during a call or without the server.
- **It gives the microphone and the camera to the page.** It holds both permissions, and gives them to the server's page only. A web view does not tell the page that the camera is allowed. The page looks for the app's object, `familyTabletApp`. If the object is there, the page can use the camera without a question on the screen.

## The back-end's live view updates by itself

The tablet reports what it shows over the WebSocket, at each change and with a heartbeat every 10 seconds. The tablet looks for a change twice a second, and the server passes each report on at once. The back-end draws the report with the tablet's own components, so there is no refresh button.

After 30 seconds without a report, the back-end says that the tablet is offline and since when, and keeps the last known screen. Both sides reconnect by themselves, and the tablet then sends its whole report again. If the back-end itself loses the server, it says so, and shows nothing as live.

The tablet's app will also [send a real screenshot](todos.md#send-real-screenshots-of-the-tablet), which can show a problem that the report cannot, such as a blank page.

## Calls

Each contact has a family member's account. The tablet calls, and the family answers on a phone or in the back-end. [calls.md](calls.md) says how to set up the two services that this needs.

1. A touch on a contact opens a socket to the server, which lasts as long as the call.
2. The account's phones and open back-end pages ring, for 45 seconds at most. The first one to answer gets the call, and the others stop.
3. Through the server, the two pages exchange what WebRTC needs to connect. The sound then goes from one to the other, encrypted, and the server neither carries nor records it.
   When they cannot reach each other, the sound goes through the relay, still encrypted. When the call is answered, the server gives each page a password for the relay, which works for 3 hours. The server makes at most 40 passwords a day, because Cloudflare bills the relay past its free allowance.
4. When either page closes its socket, the call ends. Once the family has answered, the tablet shows no button for it, so that a touch by mistake does not end the call. The back-end's **Settings** can give the button back, also during a call. The call also ends by itself when the connection is lost.

The server keeps the calls in progress in its memory only, so a restart ends them.

**The picture** goes from the tablet to the family only. Each call starts without it, and the family turns it on and off with a button. The tablet's screen says "Marie can see you" while the camera is on. Android asks for the microphone and the camera at the first setup, or the browser does as the tablet is connected. During a call, a camera that is not allowed stays off, so that no question appears in front of the tablet's user.

**On a phone,** the server sends an urgent message through Firebase, with the IDs of the call and of the tablet, and no name. The app rings, over the lock screen when the phone is locked. It then opens the back-end at `/?appel=<ID>`, a page that answers this call and shows nothing else. Firebase drops a message after 45 seconds, so that a phone never rings for a call that is over. While the app is in front, its page rings and the phone does not.

The app is the same for every family. It gets the server's address from the invitation or from the person, and the server gives it the Firebase project.

**The app's updates** come from the family's server, because the app is not on the Play Store. Once a day, the app compares its own file with the server's, and installs the new one. Android takes it only when the same key signed both.

**The apps' versions.** Both apps name their version in the `User-Agent` of each request. The server keeps the last version of each phone and tablet. It also keeps the time when each phone last spoke to it, to within ten minutes. The daily search for an update counts too, so this is right even when nobody opens the app.

The back-end lists the devices under **Settings**, then **Advanced**:

- An app is up to date if it has the server's own version, or a later one. A phone app that gives no version is older than 0.2.2.
- If a phone is in use but still has an old version five days after the date of the server's app file, someone must update it. The list says how.
- If a phone has been silent for two days, a member can remove it, which signs it out. The server refuses to remove a phone in use.

The server can refuse the phone apps before a given version (`crates/server/src/app.rs`). It refuses none today. A refused app gets the status 426 everywhere, except to download the update and to sign out. It shows a button that updates it. An app that is too old to have that button shows how to update from the browser. The server never refuses the tablet's app, because someone must come with a computer to update it.

**The history** is in the database. It has the time when each call rang, the tablet, the contact, how the call ended and how long it lasted. The server keeps it for a year, and the back-end shows the last 50 calls. Only the server's log says which way the sound went.

[ideas.md](ideas.md) keeps what is known about calls to real phones, through Twilio.

## Calls at night

The night screen keeps dim call buttons. They are on by default. The family can turn them off under **Settings** in the back-end.

## Test the sound on the real tablet first

Calls depend on the quality of the speakerphone, from where the tablet's user sits. Only a real tablet shows it.
