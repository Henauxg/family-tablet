# `just` lists the recipes. The settings in `.env` reach every recipe: see `.env.example`.
# `clippy`, `docs`, `test`, `check-python`, `install-dev-standards` and `update-standard` come from the shared files.

# If these files are missing, run `git submodule update --init dev-standards`.
import 'dev-standards/standards/just/rust.just'
import 'dev-standards/standards/just/python.just'

set dotenv-load

migrations := "crates/server/migrations"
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

# Print a link that gives a family member an account, or a new password: `just invite Paul --contact`.
[group('accounts')]
invite name *options:
    cargo run -p family_tablet_server -- invite "{{ name }}" {{ options }}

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

# Try the tablet's app on an emulator, or on a tablet with `--device`: see docs/tablet.md.
[group('tablet')]
try-tablet-app *options: pages tablet-app-to-try
    cargo build -q -p family_tablet_server
    {{ python }} scripts/try_tablet_app.py {{ options }}

[private]
[working-directory('android')]
tablet-app-to-try:
    {{ gradle }} -q --no-daemon :tablet:assembleDebug

# Create the key that signs both Android apps, once.
[group('phones')]
[working-directory('android')]
phone-app-key:
    {{ gradle }} createSigningKey

# Run every check, except those of the Android apps.
[group('develop')]
check: check-rust check-python

# Format the code.
[group('develop')]
fmt: fmt-rust fmt-python

# Check a finished branch again once it holds the newer default branch.
[group('develop')]
check-merge: fmt-check clippy check-python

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
    cargo install cargo-about --version 0.9.3 --locked --features cli

# Build the package that a server installs, in target/package.
[group('release')]
package:
    {{ bash }} scripts/package.sh

# Check, build and publish the version of Cargo.toml as a GitHub release.
[group('release')]
release:
    {{ bash }} scripts/release.sh
