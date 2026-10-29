## Why

Issue #52 asks for `[o]pen` at `Approve?` and `Merge?`. It is already built, and the merge spec, README and docs/concepts.md already show it. One thing in the issue's "Done when" is untested: the repeat after `o` at `Approve?`. Only `Merge?` has that test.

## What Changes

- Add a test that answers `o` then `l` at `Approve?` and checks that the pull request is opened once, `Approve?` is asked twice and no event is recorded.
- Add a scenario to the merge spec for it.
- No code or doc change.

## Impact

- `tests/change.rs`
- `openspec/specs/merge/spec.md` (via the delta)
