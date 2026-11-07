## Decisions

**Flags answer one prompt each.** `FACTORY_YES` makes every prompt take its first choice, which is too broad. `--approve` answers only `Approve?`, `--yes` only `Merge?` or the drop confirmation. Thread the flag to the prompt site (`Steps::approve`, `Steps::merge`, `drive::drop`) as a plain bool; do not widen `out::choose`. A flag answers only when its prompt is reached; it does not open the terminal check for any other prompt.

**`--approve` semantics.** Applies to every listed issue, like `--skip-approval`. Conflicts with `--skip-approval` and `--yolo` (clap `conflicts_with`). On an issue with no change it proposes, then approves at the prompt and builds. If the change is not waiting for approval it has no effect, and the command carries on as `fx go N`. Approval is recorded as not automatic and the issue is assigned, as a typed `y` does today.

**`--yes` on merge** takes only yes. The `open`, `edit message` and `revise` choices stay terminal-only. On `fx drop` it skips the confirmation. `--yes` on `fx merge` does not change the rebase, checks or verify steps.

**No terminal, no flag.** The existing stop lines name the flag: Approve's `its proposal waits for your approval; `fx go N --approve` approves it`, Merge's `is ready to merge; `fx merge N --yes` lands it`. `fx drop N` prints `dropping #N's change needs --yes without a terminal: fx drop N --yes` via `out::waiting` and exits `0`, replacing the bail. Locks are released because the command returns before taking one (drop) or through the normal stop path (go, merge).

**JSON.** One shared serialisable record per issue, printed pretty or compact as a single document on stdout, nothing else on stdout, no colour.
- `fx issues --json` (also with `--closed`): an array, in the order the table shows, of `{number, title, kind, phase, needs_you, cost, pull_request}`.
- `fx show N --json`: one object with the same fields plus `body` and `comments` (`[{author, created_at, body}]` in order).
- `kind`: the label's name or `null`. `phase`: the phase name `fx issues` shows in STAGE, or `null`. `needs_you`: true when `standing` is NeedsYou. `cost`: total US dollars from `costs.jsonl`, `0` when none. `pull_request`: the live change's pull request URL, `null` when no change or none yet.
- Reuse `issues::standing`, `spent_by_issue` and `events_by_issue`; the pull request comes from `drive::current(...).pull`. `show` gains the project's ctx lookups it did not need before; GitHub's own `--json` in `gh.rs` is unrelated.
- Field names are stable; add fields later, never rename.
