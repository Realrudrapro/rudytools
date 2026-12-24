# Rutex

Rutex is the first RudyTools product milestone: a local-first notes workspace.

## Features

- Create, edit, search, and delete notes.
- Persist notes in a versioned JSON file in the user's RudyTools data directory.
- Keep each save atomic and report file/data errors in the workspace.

## Data

The desktop stores notes under the operating-system-provided RudyTools data directory in
`rutex/notes.json`. The format is local and versioned. No network service is used.

## Development

Run `cargo test -p rutex` and `cargo clippy -p rutex --all-targets -- -D warnings`.
