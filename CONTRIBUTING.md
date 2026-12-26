# Contributing

Before a large change, open an issue to discuss it. You can send a small fix as a pull request directly.

[README.md](README.md#run) says how to run the project, and [docs/architecture.md](docs/architecture.md) describes how it works.

Before you open a pull request, run the checks that [README.md](README.md#develop) describes.

## Rules

- Add a test with each bug fix, and check that the test fails without the fix.
- Write each text that a page or an app shows in all [five languages](docs/architecture.md#languages). If you are not sure of a translation, say so in the pull request.
- Use made-up names and data. Do not add phone numbers, addresses, family photos or the address of a real server.
- Follow the coding standards for [Rust](docs/standards/rust/README.md) and [Python](docs/standards/python/README.md), and the [writing rules](docs/standards/writing.md) for documentation.
- Do not edit `docs/standards/`, `rustfmt.toml` or the skills in `.claude/skills/`. They are copies from [dev-standards](https://github.com/Henauxg/dev-standards).

[AGENTS.md](AGENTS.md) has the full list of rules, for people and for coding agents.

## License

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed under the [MIT License](LICENSE-MIT) and the [Apache License, Version 2.0](LICENSE-APACHE), without any additional terms or conditions.
