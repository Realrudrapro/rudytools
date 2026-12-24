# Workspace dependencies

Dependency versions and package metadata are centralized in the root `Cargo.toml`. Internal
dependencies use explicit relative package paths. `Cargo.lock` is committed because this
workspace contains an application executable.

The current dependency direction is:

```text
rudytools-desktop -> shared infrastructure, all 13 product packages
rutex/taskora/daybook/ledger -> egui, serde, serde_json, tempfile, uuid
tempo/convertly/numeris/pulse/diskwise/clipnest/sortify/seekr/qraft
                              -> product-specific UI and domain dependencies
rudy-events                  -> rudy-core
rudy-testing                 -> rudy-core
```

The storage, platform, and security crates are leaf infrastructure contracts/utilities and do
not depend on products. New external dependencies are declared in the root workspace dependency
table and selected by only the packages that use them. Product crates do not depend on the desktop
application or on one another.
