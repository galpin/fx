## 1. Runner and the needs_info case

- [x] 1.1 Add `evals/vague/` with `project/`, and `case.json` expecting `needs_info` and no check
- [x] 1.2 Add `examples/eval.rs`: case discovery and the unknown-case error, the sandbox (repo, home with copied settings, `bin/gh`, store with the factory labels), `fx triage 1` and `fx shape 1` with `FACTORY_YES=1`, verdict and final stage from the log and store, cost from `costs.jsonl`, grading with `hidden/`, and appending to `evals/results.tsv`
- [x] 1.3 Add the `eval` recipe to `justfile`; leave `check` unchanged
- [ ] 1.4 Run `just eval vague` with a real agent; confirm it passes, runs no `shape`, and appends one row

## 2. The bug case

- [x] 2.1 Add `evals/reminder-retry/` with a small Node project, `case.json` (expects `ready`, check `node --test`) and a hidden test that fails on the unfixed project
- [x] 2.2 Confirm the hidden test fails on `project/` as it stands and passes on a hand-written fix
- [ ] 2.3 Run `just eval reminder-retry`; confirm the row is correct and `hidden/` was absent from the bot's repository

## 3. The feature case

- [x] 3.1 Add `evals/slug-max-length/` with a small Node project, a clear one-function feature, `case.json` and a hidden test
- [x] 3.2 Confirm the hidden test fails on `project/` and passes on a hand-written implementation
- [ ] 3.3 Run `just eval` for all three cases and commit `evals/results.tsv`

## 4. Close out

- [x] 4.1 Mention `just eval` in AGENTS.md's commands list, as on-demand and costing money
- [x] 4.2 Run `just check`; confirm it runs no evals
