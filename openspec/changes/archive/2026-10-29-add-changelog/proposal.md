## Why

Factory has no changelog, so people who use `fx` cannot see what changed between merges.

## What Changes

- Add `CHANGELOG.md` at the repo root in the Keep a Changelog layout, with an `Unreleased` section and the headings Added, Changed, Fixed and Removed.
- Add a rule under "How we work" in `AGENTS.md`: the change that is merged adds a one-line entry to `Unreleased`, written for people who use `fx` and naming the issue number.
- The rule covers user-visible `feat`, `fix`, `perf` and breaking changes. `docs`, `test`, `refactor` and `chore` changes need no entry unless they alter behaviour.
- No backfill, no fx code to write or check entries, no release tooling.

## Impact

- Specs: new `changelog` capability.
- Files: `CHANGELOG.md`, `AGENTS.md`.
