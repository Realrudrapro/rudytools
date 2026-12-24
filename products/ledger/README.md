# Ledger

Ledger provides local expense entry, category labels, deletion, and a checked total. Amounts
are stored as integer minor units to avoid floating-point rounding. Currency is not recorded or
converted; keep entries in one currency. Run `cargo test -p ledger`.
