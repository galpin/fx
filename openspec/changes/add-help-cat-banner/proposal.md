## Why

`fx --help` opens with plain usage text. Issue #117 asks for an ASCII-art cat banner above it.

## What Changes

- The top-level `fx --help` and `fx -h` print a small ASCII cat before the usage text, using clap's `before_help` on the top-level `Cli`.
- The banner is plain text, at most 80 columns wide, with no colour.
- Subcommand help (e.g. `fx issues --help`) and all other output are unchanged.

## Impact

- `src/main.rs` (one attribute on `Cli`)
- `tests/foundation.rs` (banner test)
- `openspec/specs/cli` (delta)
