## Why

A person with a backlog runs `fx triage <n>` once per issue, or types every number into `fx triage 1 2 3`. `fx issues` already shows which issues are `not triaged`, so factory can triage that set itself.

## What Changes

- `fx triage --all` triages every open issue that `fx issues` shows as `not triaged`, in issue-number order, each as if `fx triage <n>` had run on it.
- Issues with a verdict (stale ones too), a change in progress, a place in the queue or a needs-you mark are not selected and are not errors.
- `--all` cannot be combined with issue numbers, and `fx triage` with neither is a usage error.
- It prints how many issues it will triage before starting. With none, it says so and exits successfully.
- It never offers `Shape it now?`.
- One selection rule serves both `fx issues` and `--all`.
- The `triage` spec and the README describe the flag.

## Capabilities

### New Capabilities

### Modified Capabilities

- `triage`: `fx triage --all` selects the untriaged open issues; `Offer to shape` does not apply to it.

## Impact

- `src/main.rs`: the `Triage` arguments and `triage_all`.
- `src/issues.rs`: the `not triaged` rule becomes a function `--all` also calls.
- `tests/triage.rs`, `README.md`, `openspec/specs/triage/spec.md`.
