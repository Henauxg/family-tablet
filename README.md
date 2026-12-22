# Family tablet

An always-on tablet that helps a grandparent keep track of the day and stay in touch, managed remotely by the family.

Its user never needs a menu, a password or a physical button: the screen shows the time, the day and what is coming, and one touch on a face calls that person. The interface is in French.

- **On the tablet:** a large clock, the date and part of the day, photos, messages and the agenda. Touching a contact's face calls them.
- **In the back-end:** the calls from the tablet, a live view of the tablet's screen, photos and how often they change, the contacts, and messages with the time they appear and the time they disappear.

All of this works today, with calls that stay within one network. Calls over the internet, and an Android app that rings on the family's phones, are to come.
[docs/architecture.md](docs/architecture.md) gives the stack and why.
Open [docs/mockups/index.html](docs/mockups/index.html) in a browser to see the mockups.

## Calls

The tablet calls out, and the family does not call it. A contact is linked to a family member's account, and the call rings on every back-end page which that account has open. It is free, and can show the tablet's picture to the family.
With a Twilio account, the tablet also calls the phone of a contact who has no account: [docs/calls.md](docs/calls.md) says how to set it up and what it costs.
Browsers give the microphone only to a page on HTTPS, or on the server's own computer.
The tablet does not replace a phone for emergency calls: it stops working without power or Wi-Fi.

## Run

Building needs [just](https://just.systems) and Rust. `just` alone lists every command.

```sh
just setup
just add-member <name>
just run
```

- The back-end is at http://localhost:3000, and the tablet's page at http://localhost:3000/tablette.
- To connect a tablet, open its page on it, and type the code that the back-end gives under "Tablettes".
- `just set-password <name>` and `just remove-member <name>` manage the accounts too.
- http://localhost:3000/tablette?demo shows made-up data without a connection. Add `&heure=14:05` for another time of day, and `&reponse=non` for calls that nobody answers.

`just` reads these variables from `.env`, which starts as a copy of `.env.example`:

| variable | default | for |
| --- | --- | --- |
| `FAMILY_TABLET_ADDRESS` | `127.0.0.1:3000` | where the server listens |
| `FAMILY_TABLET_DATA_FOLDER` | `data` | the database and the photos: back this folder up |
| `FAMILY_TABLET_WEB_FOLDER` | `target/dx` | the built pages |
| `FAMILY_TABLET_ALLOW_HTTP` | `false` | `true` lets other devices sign in without HTTPS: only for a test at home |
| `FAMILY_TABLET_PUBLIC_URL` | none | the server's address on the internet, for calls to phones |
| `FAMILY_TABLET_TWILIO_…` | none | the Twilio account: see [docs/calls.md](docs/calls.md) |

On the internet, the server goes behind a reverse proxy that provides HTTPS. [docs/architecture.md](docs/architecture.md) says how access is protected.

## Develop

`just check` runs the checks of a commit: format, lint and tests. `just format` formats the code.

Queries are checked against `.sqlx/` as the code compiles. After a change to one, or to the migrations, run `just prepare-queries`.

## License

The code is under either of these, at your choice:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

Two parts by others keep their own: the [Rust standard](docs/standards/rust/LICENSE), and [Twilio's SDK](crates/tablet/assets/twilio/LICENSE.md).
