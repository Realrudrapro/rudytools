# Releasing

The initial release workflow builds the desktop executable for Windows x86_64 when manually
dispatched or when a `v*` tag is pushed. It publishes the executable as a workflow artifact;
publishing installer packages and signed releases is intentionally out of scope until the
application packaging and signing process is established.

Before tagging a release:

1. Update `CHANGELOG.md` and the workspace package versions as appropriate.
2. Verify formatting, compilation, Clippy, tests, and `cargo deny check`.
3. Confirm release notes accurately describe only implemented products.
4. Create and push a version tag such as `v0.1.0`.
