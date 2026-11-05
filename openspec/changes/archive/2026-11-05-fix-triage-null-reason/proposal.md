## Why

Triage stops when the triager writes `"reason": null`. `Verdict.reason` is a `String`, so serde fails with `invalid type: null, expected a string` (seen on #193 and #205). `roles/triager.md` shows `reason` without `| null`, unlike its neighbours, which invites the null.

## What Changes

- A null `reason` in a triager report is read as an empty reason, so `check()` treats it like a missing one.
- `roles/triager.md` shows `reason` as `"<why the issue is too big for one change; only for explore>" | null`.
- A test parses a report with `"reason": null`.

## Impact

- `src/report.rs`, `roles/triager.md`.
- No change to `Verdict::check` or its callers; the field stays a `String`.
