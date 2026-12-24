# `just` lists the recipes. The settings in `.env` reach every recipe: see `.env.example`.

set dotenv-load
set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

schema_database := "sqlite:target/schema.db"
gradle := if os_family() == "windows" { ".\\gradlew.bat" } else { "./gradlew" }
# On Windows, plain `bash` can be the one of WSL.
bash := if os_family() == "windows" { "& 'C:\\Program Files\\Git\\bin\\bash.exe'" } else { "bash" }

[private]
default:
    @just --list

# Install the tools that the other recipes need.
[group('setup')]
setup:
    rustup target add wasm32-unknown-unknown
    rustup toolchain install nightly --profile minimal --component rustfmt
    cargo install dioxus-cli --version 0.7.10 --locked
    cargo install sqlx-cli --version 0.9.1 --locked --no-default-features --features sqlite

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

# Build the Android app for the family's phones: see docs/calls.md.
[group('phones')]
[working-directory('android')]
phone-app:
    {{ gradle }} :app:assembleRelease

# Build the Android app for the tablet: see docs/tablet.md.
[group('tablet')]
[working-directory('android')]
tablet-app:
    {{ gradle }} :tablet:assembleRelease

# Create the key that signs both Android apps, once.
[group('phones')]
[working-directory('android')]
phone-app-key:
    {{ gradle }} createSigningKey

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

# Test and lint both Android apps, after a change to one.
[group('develop')]
[working-directory('android')]
check-phone-app:
    {{ gradle }} testDebugUnitTest lintDebug

# Refresh `.sqlx/`, after a change to a query or a migration.
[group('develop')]
prepare-queries:
    cargo sqlx database reset -y --source crates/server/migrations --database-url {{ schema_database }}
    cargo sqlx prepare --workspace --database-url {{ schema_database }} -- --all-targets

# Install what a release needs besides `just setup` and Zig.
[group('release')]
setup-release:
    rustup target add aarch64-unknown-linux-musl
    cargo install cargo-zigbuild --version 0.25.1 --locked

# Build the package that a server installs, in target/package.
[group('release')]
package:
    {{ bash }} scripts/package.sh

# Check, build and publish the version of Cargo.toml as a GitHub release.
[group('release')]
release:
    {{ bash }} scripts/release.sh
