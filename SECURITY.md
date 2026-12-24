# Security Policy

RudyTools is in early development. Do not use it to store sensitive production data.

Please report suspected vulnerabilities privately to the repository maintainers rather than
opening a public issue. Include the affected component, impact, and steps to reproduce. Do not
include real credentials or other sensitive data in a report.

Dependencies are reviewed in CI with `cargo-deny`; security-sensitive changes should include
tests and document relevant trust boundaries.
