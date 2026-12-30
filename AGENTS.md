Before anything else, read @docs/standards/develop.md and follow it.
If `docs/standards/` is missing, first run `git submodule update --init dev-standards`, then `just install-dev-standards`.

# Family tablet

Read [README.md](README.md) for what the project does. [docs/architecture.md](docs/architecture.md) gives the stack and why.

## Rules

- Rust code follows [docs/standards/rust/](docs/standards/rust/README.md). Every crate is application code.
- Python code follows [docs/standards/python/](docs/standards/python/README.md).
- Before committing, run `just fmt`, then `just check`.
- After a change to a query or to `crates/server/migrations/`, run `just prepare-queries`, and commit `.sqlx/`.
- After a change to `android/`, run `just check-phone-app`. After one to the tablet's app, also run `just try-tablet-app`, when the computer has the memory.
- The pages run under a strict content policy (`crates/server/src/security_headers.rs`): no inline script, and nothing from another site.
- `docs/standards/`, `rustfmt.toml` and the skills in `.claude/skills/` and `.agents/skills/` are copies from [dev-standards](https://github.com/Henauxg/dev-standards), which is a git submodule here. Git tracks only the copy of `rustfmt.toml`. Make a change in the dev-standards repository first, then run `/update-dev-standards` here if the user asks for it. The scripts need Deno 2.9 or later.
- The tablet's interface is in large text, and never needs a physical button.
- Put each text that a page or an Android app shows in the texts files: `crates/screen/src/texts/`, `crates/admin/src/texts/` and the `strings.xml` files of `android/`. Write it in all five languages, and keep the tone that each file already has. [docs/architecture.md](docs/architecture.md#languages) says more.
- No phone numbers, addresses or family photos go in this repository either.
