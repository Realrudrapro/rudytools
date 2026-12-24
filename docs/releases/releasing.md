# Releasing

The release workflow builds the desktop executable for Windows x86_64 when manually
dispatched or when a `v*` tag is pushed. It publishes a workflow artifact for both triggers
and attaches the executable to the GitHub Release for version tags. Installer packages and
signed releases remain out of scope until the application packaging and signing process is
established.

Before tagging a release:

1. Update `CHANGELOG.md` and the workspace package versions as appropriate.
2. Verify formatting, compilation, Clippy, tests, and `cargo deny check`.
3. Confirm release notes accurately describe only implemented products.
4. Create and push a version tag such as `v0.1.0`.
