# Family tablet

An always-on tablet that helps a grandparent keep track of the day and stay in touch, managed remotely by the family.

Its user never needs a menu, a password or a physical button: the screen shows the time, the day and what is coming, and one touch on a face calls that person. The interface is in French.

- **On the tablet:** a large clock, the date and part of the day, photos, messages and the agenda. Touching a contact's face starts an audio call to their real phone number.
- **In the back-end:** a live view of the tablet's screen, photos and how often they change, and messages with the time they appear and the time they disappear.

Messages, the agenda, accounts and tablets work today. Photos and contacts are still made up, and calls are simulated.
[docs/architecture.md](docs/architecture.md) gives the planned stack and why.
Open [docs/mockups/index.html](docs/mockups/index.html) in a browser to see the mockups.

## Calls

The tablet calls out, and the family does not call it. The plan is a Wi-Fi tablet and a provider billed by the minute, such as Twilio, which costs less than a tablet with a SIM card up to a few hours of calls a month.
The tablet does not replace a phone for emergency calls: it stops working without power or Wi-Fi.

## Run

Building needs the `wasm32-unknown-unknown` target and the Dioxus CLI, `dx`, 0.7.10.

```sh
dx build --release --platform web -p family_tablet_page
dx build --release --platform web -p family_tablet_admin
cargo run -p family_tablet_server -- add-member <name>
cargo run -p family_tablet_server
```

- The back-end is at http://localhost:3000, and the tablet's page at http://localhost:3000/tablette.
- To connect a tablet, open its page on it, and type the code that the back-end gives under "Tablettes".
- `set-password <name>` and `remove-member <name>` manage the accounts too.
- http://localhost:3000/tablette?demo shows made-up data without a connection. Add `&heure=14:05` for another time of day, and `&reponse=non` for calls that nobody answers.

| variable | default | for |
| --- | --- | --- |
| `FAMILY_TABLET_ADDRESS` | `127.0.0.1:3000` | where the server listens |
| `FAMILY_TABLET_DATA_FOLDER` | `data` | the database: back this folder up |
| `FAMILY_TABLET_WEB_FOLDER` | `target/dx` | the built pages |
| `FAMILY_TABLET_ALLOW_HTTP` | `false` | `true` lets other devices sign in without HTTPS: only for a test at home |

On the internet, the server goes behind a reverse proxy that provides HTTPS. [docs/architecture.md](docs/architecture.md) says how access is protected.

## Develop

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo +nightly fmt
```

Queries are checked against `.sqlx/` as the code compiles. After a change to one, or to the migrations, with `DATABASE_URL` set to `sqlite:target/schema.db`:

```sh
cargo sqlx database create
cargo sqlx migrate run --source crates/server/migrations
cargo sqlx prepare --workspace -- --all-targets
```
