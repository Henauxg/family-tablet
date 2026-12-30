# Family tablet

Family tablet turns a tablet into an always-on screen for a grandparent. It shows a large clock, the date, the part of the day, family photos and messages. Touching a contact's face calls them. There are no menus or passwords to deal with.

The family manages the tablet from a website, the **back-end**, where they can:

- write messages and choose when they appear and disappear
- add photos and set how often they change
- manage the contacts
- see the tablet's screen live, and the calls it made

There are also two **Android apps**. **Family Desk**, for the family's phones, opens the back-end and rings when the tablet calls. **Family Screen** keeps the tablet on its page.

The pages and the apps are in **English, French, German, Spanish and Italian**. The family chooses the tablet's language. The back-end and Family Desk follow the language of the browser or the phone.

More documentation:

- [Architecture](docs/architecture.md)
- [Hosting](docs/hosting.md)
- [Tablet setup](docs/tablet.md)
- [Call setup](docs/calls.md)
- [To-dos](docs/todos.md) and [ideas](docs/ideas.md)

## Quick look

**The tablet**

| ![A message next to the clock, and a button to call Marie](docs/screenshots/message.png) | ![A photo next to the clock, and a button to call Marie](docs/screenshots/photos.png) |
| --- | --- |
| Message | Photos |
| ![A green screen that says who is being called](docs/screenshots/call.png) | ![An amber clock on a black screen](docs/screenshots/night.png) |
| Call | Night |

**The back-end**

![The home page, with the live view of the tablet and the message it shows](docs/screenshots/back-end.png)

## Calls

Calls only go from the tablet to the family. They are free.

- Each contact is linked to a family member's account. A call rings on that person's phones and in any back-end page they have open.
- The family can turn the tablet's camera on and off during a call.
- By default, calls **only work within one network** and only ring in open pages. To call over the internet and ring phones, follow [docs/calls.md](docs/calls.md).
- Browsers only allow the microphone on **HTTPS** pages, or on the computer that runs the server.

## Run

You need Rust, [just](https://just.systems) and [Deno](https://docs.deno.com/runtime/) 2.9 or later.

Some of the `just` commands and the coding standards come from the git submodule [dev-standards](https://github.com/Henauxg/dev-standards). `just` does not start without it. In a new clone, run:

```sh
git submodule update --init dev-standards
just install-dev-standards
```

Run both commands again after a pull that changes `dev-standards`.

Then run `just` to list the commands, or start the server:

```sh
just setup
just add-member <name>   # asks for a password of at least 20 characters
just run
```

- The back-end is at http://localhost:3000, and the tablet page is at http://localhost:3000/tablette.
- To connect a tablet, open the tablet page on it, or [the tablet app](docs/tablet.md), and type the code shown in the back-end under "Settings".
- `just invite <name>` prints a link that lets someone choose their own password. Add `--contact` to let the tablet call them. It needs `FAMILY_TABLET_PUBLIC_URL`: see [docs/hosting.md](docs/hosting.md#invite-the-family).
- `just set-password <name>` and `just remove-member <name>` also manage accounts.
- http://localhost:3000/tablette?demo shows made-up data and needs no connected tablet. Add `&heure=14:05` to change the time of day, or `&reponse=non` to simulate unanswered calls. A simulated call that is answered ends by itself after a minute and a half.

To change a setting, copy `.env.example` to `.env` and edit it. `just` reads these variables from it:

| variable | default | for |
| --- | --- | --- |
| `FAMILY_TABLET_ADDRESS` | `127.0.0.1:3000` | where the server listens |
| `FAMILY_TABLET_PUBLIC_URL` | none | the address that the family opens, such as `https://famille.example`, for the invitations |
| `FAMILY_TABLET_DATA_FOLDER` | `data` | the database and the photos (back up this folder) |
| `FAMILY_TABLET_WEB_FOLDER` | `target/dx` | the built pages |
| `FAMILY_TABLET_ALLOW_HTTP` | `false` | `true` lets other devices sign in without HTTPS (only for tests at home) |
| `FAMILY_TABLET_RELAY_KEY_ID`, `FAMILY_TABLET_RELAY_KEY_SECRET` | none | calls over the internet, through Cloudflare's relay |
| `FAMILY_TABLET_FIREBASE_ACCOUNT_FILE`, `FAMILY_TABLET_FIREBASE_APP_FILE` | none | the two files needed to ring the family's phones |
| `FAMILY_TABLET_PHONE_APP_FILE` | where `just phone-app` makes it | the phone app that the family downloads from the server |

To put the server on the internet, run it behind a reverse proxy that provides HTTPS, as described in [docs/hosting.md](docs/hosting.md). [docs/architecture.md](docs/architecture.md#security) describes how the server protects access.

## Develop

Run `just fmt` and `just check` before committing. `just check` verifies the formatting, runs the lints and tests, and builds the code's documentation. It also checks the Python code and the SQL migrations. Both commands also need [uv](https://docs.astral.sh/uv/) 0.9.17 or later. It downloads the Python tools into `.python-tools` the first time, and the SQL formatter into `.sql-tools` when there is a new migration.

SQL queries are checked against `.sqlx/` at compile time. After changing a query or a migration, run `just prepare-queries` and commit `.sqlx/`.

Both Android apps are in `android/`. Run `just check-phone-app` to check them, and [`just try-tablet-app`](docs/tablet.md#try-a-change-to-the-app) to try the tablet's app on an emulator.

## Release

To publish a GitHub release:

1. Change `version` in `Cargo.toml`.
2. Run `cargo update --workspace`, which writes the new version in `Cargo.lock`.
3. Commit both files, and push to `main`.
4. Run `just release`.

`just release` runs the checks, including those of the Android apps. It then builds and uploads:

- `family-tablet-<version>-linux-arm64.tar.gz`, with its checksum: the server, the pages and the phone app. [docs/hosting.md](docs/hosting.md#install-a-release) lists the contents.
- `family-tablet-<version>-tablet.apk`: the tablet app.
- `family-tablet-<version>-tablet-licenses.txt`: the licenses of the libraries in the tablet app.

To build these files without publishing them, run `just package`. It writes them to `target/package`.

A release includes the licenses of the libraries that it contains. If a library has a license that the project does not accept yet, `just package` stops at its start. Read this license. If the project can use it, add it to `scripts/license_notices/about.toml` or `android/allowed-licenses.json`.

Before the first release on a computer, install [Zig](https://ziglang.org/download) (used to compile the C code for Linux) and the [GitHub CLI](https://cli.github.com), then run `just setup-release` and `gh auth login`. The Android apps need Java 17 or later, the Android SDK and [the key that signs them](docs/calls.md#the-app-for-android-phones).

## License

Licensed under either of these, at your option:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

The submodule [dev-standards](https://github.com/Henauxg/dev-standards) has its own licenses, in its folders.

The English words of the proposed passwords (`crates/admin/src/proposed_password_words_english.txt`) are the [large list](https://www.eff.org/files/2016/07/18/eff_large_wordlist.txt) of the Electronic Frontier Foundation, under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
