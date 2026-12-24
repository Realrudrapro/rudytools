# Initial threat model

## Scope and trust boundaries

RudyTools is a local desktop application. Product data and preferences are intended to remain on
the user's device. The native shell and product crates are trusted code; imported files, clipboard
contents, and future external integrations must be treated as untrusted input.

## Foundation controls

- Resolve application directories through `rudy-platform`; do not use machine-specific paths.
- Keep persistence scoped to app-owned locations and surface I/O and parse failures.
- Use `rudy-security::SecretString` to reduce accidental formatting disclosure. It does not
  guarantee secure memory erasure.
- Review dependency advisories and licenses with the `cargo-deny` CI check.

Product-specific threat models, permissions, and data retention rules must be documented as each
product is implemented.
