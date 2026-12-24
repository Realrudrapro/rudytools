# Architecture overview

RudyTools is a local-first Rust workspace with a native eframe desktop host. The host owns global
navigation, application preferences, product discovery, and shared presentation. Product-specific
domain logic and UI live in separately addressable product crates.

## Dependency direction

`rudytools-desktop` may depend on product crates and shared infrastructure. Product crates may
depend on shared infrastructure, never on the desktop executable or another product. Shared
crates depend only on lower-level shared crates and external libraries; the initial dependency
graph is intentionally shallow.

The foundation includes:

- `rudy-core`: stable product identifiers and catalog contracts.
- `rudy-ui`: egui theme tokens and shared visual style.
- `rudy-config`: serializable desktop preferences.
- `rudy-storage`: product-owned repository contract.
- `rudy-platform`: per-user OS directory resolution.
- `rudy-events`: in-process shell event fan-out.
- `rudy-logging`: structured tracing initialization.
- `rudy-security`: redacted sensitive-string wrapper.
- `rudy-testing`: reusable deterministic test fixtures.

Each of the thirteen product packages owns its user-facing interface and product behavior. Local-first products
keep their data in user-scoped files; system/file tools enforce explicit local operations and
bounded scans. The desktop shell opens product workspaces directly. Product-specific limitations
and data behavior are documented in each product README.

See the accepted decisions in [docs/decisions](../decisions/).
