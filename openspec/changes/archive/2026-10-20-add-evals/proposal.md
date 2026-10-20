## Why

Unit tests with a scripted agent prove factory's plumbing, not that real bots turn real issues into working commits. We need on-demand evals that run real agents end to end, so we can see whether the system works and whether a change to a brief or a skill made it better or worse.

## What Changes

- Add `evals/<case>/` fixtures: `project/` (a tiny project), `case.json` (issue title and body, expected triage verdict, check command) and `hidden/` (grading-only files).
- Add `examples/eval.rs`, a runner that reuses the fake `gh`, runs `fx triage 1` and then `fx shape 1` on each case in a temporary repository, grades the result, and appends one row per case to `evals/results.tsv`.
- Add `just eval [case...]`, which builds `fx` and the examples, then runs the named cases or all of them.
- Add three starting cases: a retry bug in a small Node project, a small feature, and a vague issue that must come back `needs_info`.
- `just check` does not run evals.

## Capabilities

### New Capabilities
- `evals`: on-demand end-to-end evals with real agents, their grading, and the results log.

### Modified Capabilities

None.

## Impact

- New: `examples/eval.rs`, `evals/**`, a `justfile` recipe, a short README/AGENTS note.
- No change to `src/`. The runner reads `events.jsonl` and `costs.jsonl` as they are.
- Evals spend real money and need the person's own agent settings; they are never run by tests or `just check`.
