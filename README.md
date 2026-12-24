# RudyTools

RudyTools is a local-first desktop software ecosystem by RealRudra Productions. Its native
desktop shell is built with Rust, egui, and eframe, and integrates thirteen independently
packaged Rust products.

## Status

The desktop shell provides a dashboard, searchable and filterable product library, favorites,
recent products, and appearance settings for theme, accent color, built-in font family, text
size, and interface density. All thirteen product packages are integrated as usable first
vertical slices; their supported features and data/safety limits are listed in
[the product catalog](docs/products/README.md).

## Build and run

Install the stable Rust toolchain with the `rustfmt` and `clippy` components, then from the
repository root run:

```powershell
cargo run -p rudytools-desktop
```

Verify the workspace with `cargo fmt --all -- --check`, `cargo check --workspace`,
`cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.

## Download for Windows

Download the latest Windows x86_64 installer from
[GitHub Releases](https://github.com/Realrudrapro/rudytools/releases/latest). Run the setup
file to install RudyTools, add a Start Menu shortcut, and optionally create a desktop
shortcut. The installer includes an uninstaller.

See [development setup](docs/development/setup.md), [architecture](docs/architecture/overview.md),
and [workspace dependencies](docs/architecture/workspace-dependencies.md).

## Products

The product lineup and current implementation status are documented in
[docs/products/README.md](docs/products/README.md).

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md) before submitting work.
