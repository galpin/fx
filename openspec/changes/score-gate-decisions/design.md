## Context

The log holds the decision (`judged`, else the triage verdict) and the person's moves (`approved`, `revised`, `resumed`, `dropped`, `merged`). It holds no revert and no follow-up issue.

## Decisions

- **Unit.** One change: the events from a `started` to the next, scored with `log::decision` over them, so a later `judged` replaces an earlier one. The decision's time is the `at` of the event that set it. A change with no decision, or no `started`, is not scored.
- **Person's moves.**
  - *Asked for changes*: `revised` or `resumed` anywhere in the change.
  - *Approved unchanged*: `approved` with `automatic: false` and no asked-for changes.
  - `approved` with `automatic: true` is not the person's judgement, so it counts as no outcome.
- **Score**, first match:

  | Person did | `none`/`merge` | `full` |
  |---|---|---|
  | dropped, or asked for changes | false safe | right |
  | approved unchanged, merged | right | false unsafe |
  | approved unchanged, not merged | unscored | false unsafe |
  | nothing yet | unscored | unscored |

  The issue defines right only for `none`/`merge`. For `full` I take the person revising or dropping as right, since the gate asked for the scrutiny that changed the outcome.
- **Counts against.** A revert or follow-up inside the window turns a right `none`/`merge` into a false safe, and changes nothing else. It is not its own column. A decision under 14 days old can still flip; the report scores what the log, git and GitHub show now.
- **Where the data comes from.** Computed when the report runs, so there is no new event and no migration:
  - Reverts: `git log` on the base branch, one pass with `%H%x1f%ct%x1f%B`, keeping commits whose subject starts with `Revert`.
  - Follow-ups: one `gh issue list --state all` through the existing `Gh::list`, keeping issues labelled `bug` other than the change's own.
  - A text names a number when it holds `#<n>` with no digit after it. The issue number is the log's; the pull request number is the last path segment of the `pull_opened` url. Commit time and issue `createdAt` must fall within 14 days after the decision (not before it).
  - `gh` and `git` are read only when some change would otherwise be right, since only those can flip. A failed read prints a warning and scores without it.
- **Report.** One row per level (`none`, `merge`, `full`) with `DECIDED`, `RIGHT`, `FALSE SAFE`, `FALSE UNSAFE`, `UNSCORED`, `HIT RATE`. Hit rate is right over right plus false safe plus false unsafe, shown as `-` when nothing is scored. Unscored decisions are in `DECIDED` only. With no decisions it says so and exits `0`.
- **Shadow mode.** The scorer is read-only and called only from `fx gate report`; no run reads it.
- **Pure core.** Scoring is a function over `Vec<Record>`, the reverts and the issues, so tests need neither git nor gh.
