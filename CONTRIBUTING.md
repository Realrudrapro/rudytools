# Contributing

## Development

Use the stable Rust toolchain specified by `rust-toolchain.toml`. Before opening a pull request,
run formatting, workspace checks, Clippy, and tests; commands and setup are in
[the development guide](docs/development/setup.md).

Keep product business logic inside its product crate. Shared crates may contain only genuinely
shared contracts and infrastructure, and must not depend on product or application crates.
Document public APIs, provide focused tests for behavior, and avoid claiming planned product
features as complete.

## Pull requests

Use the pull request template, describe user-visible behavior and validation, and keep each change
focused. Changes that alter architecture should include or update an ADR in `docs/decisions/`.
