# Family tablet

An always-on tablet for a grandparent, managed remotely by the family.

- **On the tablet:** a large clock, the date and part of the day, photos, messages and the agenda. Touching a contact's face starts an audio call to their real phone number.
- **In the back-end:** a live view of the tablet's screen, photos and how often they change, and messages with the time they appear and the time they disappear.

Today the repository holds the mockups, the tablet's screen with made-up data and simulated calls, and a server that serves it.
[docs/architecture.md](docs/architecture.md) gives the planned stack and why.
Open [docs/mockups/index.html](docs/mockups/index.html) in a browser to see the mockups.

## Calls

The tablet calls out, and the family does not call it. The expected use is under 2 hours a month, so the plan is a Wi-Fi tablet and a provider billed by the minute, such as Twilio, rather than a SIM card.
The tablet does not replace a phone for emergency calls: it stops working without power or Wi-Fi.

## Develop

```sh
dx build --release --platform web -p family_tablet_screen
cargo run -p family_tablet_server
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo +nightly fmt
```

The server listens on `127.0.0.1:3000`. Set `FAMILY_TABLET_ADDRESS` to change it: `0.0.0.0:3000` lets a phone or a tablet on the same Wi-Fi open the page.
Add `?heure=14:05` to the page's address to see it at another time of day.
With `?reponse=non`, the simulated calls stay unanswered.
Building the page needs the `wasm32-unknown-unknown` target and the Dioxus CLI, `dx`, 0.7.10.
