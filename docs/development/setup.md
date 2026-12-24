# Development setup

## Prerequisites

- Rust stable (the repository pins the `stable` channel).
- `rustfmt` and `clippy` components.
- On Windows, the Visual Studio C++ build tools required by native Rust dependencies.

## Commands

From the repository root in PowerShell:

```powershell
cargo run -p rudytools-desktop
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

The `cargo-deny` CI job checks dependency advisories, licenses, and source configuration. Install
`cargo-deny` locally to run `cargo deny check`.

The release build process is documented in [the release guide](../releases/releasing.md).

## Local-first data

Use `rudy-platform` to resolve per-user application locations instead of hardcoding paths.
Product storage belongs to its product milestone and should use the shared repository contracts
where appropriate. Do not write to arbitrary filesystem locations.
