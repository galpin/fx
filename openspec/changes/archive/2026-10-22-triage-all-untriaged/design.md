## Context

`fx issues` decides `not triaged` in `standing` (`src/issues.rs`): not needs-you, no live change, not queued, and no `Event::Triaged` in the log. `fx triage 1 2 3` already triages a list, carries on after a failure and exits non-zero at the end.

## Decisions

- **One rule.** Split the `not triaged` test out of `standing` so `fx issues` and `--all` share it. Add `issues::untriaged(ctx) -> Result<Vec<u64>>`, which reads `ctx.log.records()` and `ctx.gh.list()` and returns the numbers in ascending order. `standing` keeps its labels and calls the same test.
- **Arguments.** `issues: Vec<u64>` gets `required_unless_present = "all"` and `conflicts_with = "all"`; `--all` is a bool. clap's own errors cover both misuse cases.
- **Run.** `--all` resolves to a list and goes through the existing `triage_all` loop, with the offer to shape off. The offer is already limited to a single number; `--all` with one match must not offer it, so the loop takes the offer as a parameter instead of inferring it from the list length.
- **Failures.** Same as several numbers: report, continue, exit non-zero at the end. Live changes cannot fail the run, because the selection excludes them.
- **Cap.** `ctx.gh.list()` caps its result and prints a notice at the cap; `--all` inherits that and triages what it saw.
- **Count.** Print `Triaging N issues` before the first one; with none print `Nothing to triage` and return `Ok`.

## Risks

- Cost scales with the number of issues; the count line gives the person a chance to press Ctrl-C.
