# Releasing

The release workflow builds the desktop executable for Windows x86_64 and packages it in an
Inno Setup installer when manually dispatched or when a `v*` tag is pushed. It publishes the
installer as a workflow artifact for both triggers and attaches it to the GitHub Release for
version tags. Signed releases remain out of scope until the signing process is established.

Before tagging a release:

1. Update `CHANGELOG.md` and the workspace package versions as appropriate.
2. Verify formatting, compilation, Clippy, tests, and `cargo deny check`.
3. Confirm release notes accurately describe only implemented products.
4. Create and push a version tag such as `v0.1.0`.
