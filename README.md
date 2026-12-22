# Family tablet

An always-on tablet for a grandparent, managed remotely by the family.

- **On the tablet:** a large clock, the date and part of the day, photos, messages and the agenda. Touching a contact's face starts an audio call to their real phone number.
- **In the back-end:** a live view of the tablet's screen, photos and how often they change, and messages with the time they appear and the time they disappear.

Today the repository holds the mockups and a server that only answers `/health`.
[docs/architecture.md](docs/architecture.md) gives the planned stack and why.
Open [docs/mockups/index.html](docs/mockups/index.html) in a browser to see the mockups.

## Calls

The tablet calls out, and the family does not call it. The expected use is under 2 hours a month, so the plan is a Wi-Fi tablet and a provider billed by the minute, such as Twilio, rather than a SIM card.
The tablet does not replace a phone for emergency calls: it stops working without power or Wi-Fi.

## Develop

```sh
cargo run -p family_tablet_server
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo +nightly fmt
```

The server listens on `127.0.0.1:3000`. Set `FAMILY_TABLET_ADDRESS` to change it.
