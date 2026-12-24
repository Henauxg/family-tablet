# Family tablet

An always-on tablet that helps a grandparent keep track of the day and stay in touch, managed remotely by the family.

Its user never needs a menu, a password or a physical button: the screen shows the time, the day and what is coming, and one touch on a face calls that person. The interface is in French.

- **On the tablet:** a large clock, the date and part of the day, photos and messages. Touching a contact's face calls them.
- **In the back-end:** the calls from the tablet, a live view of the tablet's screen, photos and how often they change, the contacts, and messages with the time they appear and the time they disappear.
- **On the family's phones:** an Android app, which is the back-end and rings when the tablet calls.

The tablet has an Android app too, which keeps the screen on its page: see [docs/tablet.md](docs/tablet.md).

[docs/architecture.md](docs/architecture.md) gives the stack and why, [docs/todos.md](docs/todos.md) what comes next, and [docs/ideas.md](docs/ideas.md) what may come one day.
Open [docs/mockups/index.html](docs/mockups/index.html) in a browser to see the mockups.

## Calls

The tablet calls out, and the family does not call it. Each contact has a family member's account, and the call rings on that member's phones and open back-end pages. It is free. During the call, the family can turn the tablet's camera on and off.
Without further setup, calls stay within one network and ring in open pages only. [docs/calls.md](docs/calls.md) adds the internet and the phones.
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
- To connect a tablet, open its page on it, or [its app](docs/tablet.md), and type the code that the back-end gives under "Réglages".
- `just set-password <name>` and `just remove-member <name>` manage the accounts too.
- http://localhost:3000/tablette?demo shows made-up data without a connection. Add `&heure=14:05` for another time of day, and `&reponse=non` for calls that nobody answers.

`just` reads these variables from `.env`, which starts as a copy of `.env.example`:

| variable | default | for |
| --- | --- | --- |
| `FAMILY_TABLET_ADDRESS` | `127.0.0.1:3000` | where the server listens |
| `FAMILY_TABLET_DATA_FOLDER` | `data` | the database and the photos: back this folder up |
| `FAMILY_TABLET_WEB_FOLDER` | `target/dx` | the built pages |
| `FAMILY_TABLET_ALLOW_HTTP` | `false` | `true` lets other devices sign in without HTTPS: only for a test at home |
| `FAMILY_TABLET_RELAY_KEY_ID`, `FAMILY_TABLET_RELAY_KEY_SECRET` | none | calls over the internet, through Cloudflare's relay |
| `FAMILY_TABLET_FIREBASE_ACCOUNT_FILE`, `FAMILY_TABLET_FIREBASE_APP_FILE` | none | the two files with which the family's phones ring |
| `FAMILY_TABLET_PHONE_APP_FILE` | where `just phone-app` makes it | the phone app that the server gives to the family |
| `FAMILY_TABLET_PHONE_APP_SERVER` | none | the server's address, built into the phone app |
| `FAMILY_TABLET_TABLET_APP_SERVER` | none | the server's address, built into the tablet's app |

On the internet, the server goes behind a reverse proxy that provides HTTPS: see [docs/hosting.md](docs/hosting.md). [docs/architecture.md](docs/architecture.md) says how access is protected.

## Develop

`just check` runs the checks of a commit: format, lint and tests. `just format` formats the code.

Queries are checked against `.sqlx/` as the code compiles. After a change to one, or to the migrations, run `just prepare-queries`.

The two Android apps are in `android/`: `just check-phone-app` runs the checks of both.

## Release

`just release` publishes the version of `Cargo.toml` as a GitHub release, from any computer. To make the next one, change `version` there, commit, push to `main`, and run it.

It runs `just check`, then builds one archive, `family-tablet-<version>-linux-arm64.tar.gz`, and its checksum. [docs/hosting.md](docs/hosting.md#install-a-release) says what is inside. `just package` only builds the archive, in `target/package`.

Once per computer, install [Zig](https://ziglang.org/download), which builds the C code for Linux, and the [GitHub CLI](https://cli.github.com). Then run `just setup-release` and `gh auth login`.

## License

The code is under either of these, at your choice:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

The [Rust standard](docs/standards/rust/LICENSE) keeps its own.
