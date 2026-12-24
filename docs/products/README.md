# Product roadmap

Each product is an independently maintained Rust package with its own UI, domain logic, tests,
and documentation. Current behavior and limitations are called out explicitly below and in each
product README.

| Product | Category | Intended purpose | Status |
|---|---|---|---|
| Rutex | Productivity | Notes and knowledge management | Available: local notes |
| Taskora | Productivity | Task management | Available: local task lists |
| Tempo | Productivity | Focus sessions and timers | Available: focus timer |
| Daybook | Productivity | Calendar and scheduling | Available: local agenda |
| Pulse | System | System monitoring | Available: read-only CPU/memory |
| Diskwise | System | Storage analysis | Available: bounded read-only scan |
| Clipnest | System | Clipboard management | Available: manual session history |
| Ledger | Personal management | Expense tracking and budgeting | Available: local expense ledger |
| Sortify | Organization | File organization | Available: previewed safe moves |
| Seekr | Organization | Desktop search | Available: bounded filename search |
| Convertly | Everyday utilities | Unit conversion | Available: common units |
| Numeris | Everyday utilities | Calculator | Available: arithmetic |
| Qraft | Everyday utilities | QR generation and reading | Available: generate/decode images |

All thirteen product packages now have independent entry points, UI modules, core behavior, tests,
and per-product documentation. These are first usable vertical slices rather than feature-complete
enterprise releases; each README states the supported scope and safety limits.
