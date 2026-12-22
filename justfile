# `just` lists the recipes. The settings in `.env` reach every recipe: see `.env.example`.

set dotenv-load
set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

schema_database := "sqlite:target/schema.db"

[private]
default:
    @just --list

# Install the tools that the other recipes need.
[group('setup')]
setup:
    rustup target add wasm32-unknown-unknown
    rustup toolchain install nightly --profile minimal --component rustfmt
    cargo install dioxus-cli --version 0.7.10 --locked
    cargo install sqlx-cli --version 0.8.6 --locked --no-default-features --features sqlite

# Build both pages, then start the server.
[group('run')]
run: pages serve

# Start the server with the pages as they are.
[group('run')]
serve:
    cargo run -p family_tablet_server

# Build the tablet's page and the back-end.
[group('run')]
pages:
    dx build --release --platform web -p family_tablet_page
    dx build --release --platform web -p family_tablet_admin

# Give this computer's server a temporary public HTTPS address.
[group('run')]
tunnel:
    cloudflared tunnel --url http://localhost:3000

# Create an account for a family member.
[group('accounts')]
add-member name:
    cargo run -p family_tablet_server -- add-member "{{ name }}"

# Change a member's password, and sign them out everywhere.
[group('accounts')]
set-password name:
    cargo run -p family_tablet_server -- set-password "{{ name }}"

# Remove a member's account.
[group('accounts')]
remove-member name:
    cargo run -p family_tablet_server -- remove-member "{{ name }}"

# Run every check that a commit must pass.
[group('develop')]
check: format-check lint test

# Format the code.
[group('develop')]
format:
    cargo +nightly fmt

[private]
format-check:
    cargo +nightly fmt --check

[group('develop')]
lint:
    cargo clippy --workspace --all-targets -- -D warnings

[group('develop')]
test:
    cargo test --workspace

# Refresh `.sqlx/`, after a change to a query or a migration.
[group('develop')]
prepare-queries:
    cargo sqlx database reset -y --source crates/server/migrations --database-url {{ schema_database }}
    cargo sqlx prepare --workspace --database-url {{ schema_database }} -- --all-targets

# Replace Twilio's SDK with another version.
[group('develop')]
twilio-sdk version:
    npm pack "@twilio/voice-sdk@{{ version }}" --pack-destination target
    tar -xzf "target/twilio-voice-sdk-{{ version }}.tgz" -C crates/tablet/assets/twilio --strip-components 2 package/dist/twilio.min.js
    tar -xzf "target/twilio-voice-sdk-{{ version }}.tgz" -C crates/tablet/assets/twilio --strip-components 1 package/LICENSE.md
    @echo "Now write {{ version }} in crates/tablet/assets/twilio/README.md, and place a test call."
