## Why

`fx init` is the last MVP command and is still a stub, so a repository cannot be set up for factory: no checks, no OpenSpec, no labels. The README's "fx init" section is the spec.

## What Changes

- `fx init` checks the environment, has the verifier propose the project's checks, runs them once on a clean worktree, asks the person to confirm, sets up OpenSpec and factory's labels, optionally has the verifier write a verify skill, and lands `.factory/settings.jsonc` as one commit, `chore: set up factory`.
- A second run offers only what is missing.
- The setup is not a change: it has no issue and no events in the change log. Bot attempts and costs are recorded under issue `0`, which is reserved for the setup.
- The squash-and-land code in `src/merge.rs` becomes a function that `fx merge` and `fx init` both call.
- The README's step 7 and Getting started text drop "built as a change that factory verifies and reviews".
- The crate-level `#![allow(dead_code)]` in `src/main.rs` is removed, and whatever it hid is deleted.

## Capabilities

### New Capabilities
- `init`: what `fx init` checks, asks, sets up and lands.

### Modified Capabilities

None. `fx merge` behaves as before.

## Impact

`src/init.rs` (new), `src/merge.rs`, `src/main.rs`, `src/report.rs`, `src/drive.rs`, `src/bot.rs` and `src/gh.rs` where the dead-code cleanup reaches, `briefs/` (a new brief), `README.md`.
