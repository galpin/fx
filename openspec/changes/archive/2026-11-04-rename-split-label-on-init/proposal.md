## Why

Split became the parent phase, but `fx init` only renames `fx: shaping` to `fx: proposing`. On an older repo it creates a new empty `fx: parent` and leaves `fx: split` and the issues that carry it (#210).

## What Changes

- `fx init` renames `fx: split` to `fx: parent` the same way it renames `fx: shaping`: only when the old label exists and the new one does not, under the same confirmation, with `gh label edit`.

## Impact

- `src/init.rs`: `RENAMED_LABELS` and its test.
- `openspec/specs/init`: the rename requirement.
