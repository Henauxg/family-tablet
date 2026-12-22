# Family tablet

Read [README.md](README.md) for what the project does. [docs/architecture.md](docs/architecture.md) gives the stack and why. The mockups are in [docs/mockups/](docs/mockups/index.html).

## Rules

- Rust code follows [docs/standards/rust/](docs/standards/rust/README.md). Every crate is application code.
- Before committing, run `cargo +nightly fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
- After a change to a query or to `crates/server/migrations/`, run `cargo sqlx prepare` as README.md says, and commit `.sqlx/`.
- The pages run under a strict content policy (`crates/server/src/security_headers.rs`): no inline script, and nothing from another site.
- Three skills review a change: `/review` looks for bugs, `/review-standard` checks the coding standard, and `/review-architecture` checks a crate's design.
- `docs/standards/rust/` and the three review skills are copies from [rust-standard](https://github.com/Henauxg/rust-standard). Make a change there first, then copy it here as its README says.
- The tablet's interface is in French, in large text, and never needs a physical button.
- A commit message has a plain English subject in the imperative and a short body, with no `Co-Authored-By` or other trailer.
- No secrets, phone numbers, addresses or family photos go in this repository. Test data is made up.
