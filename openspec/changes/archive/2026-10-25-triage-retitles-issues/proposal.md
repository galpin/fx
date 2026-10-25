## Why

The title people give an issue is often vague or misleading, and triage already rewrites the body. Triage should also replace a poor title with a clear one.

## What Changes

- The triager's report can carry a new `title`. Absent or null keeps the title.
- Triage sets the new title on the issue in the same writes as the body rewrite, after the verdict is complete.
- The reporter's title is kept in the Original issue section.
- The triager brief and the `triage-issue` skill say when to propose a title (unclear, misleading, too vague) and when to leave it, and that it names the subject and guesses no cause.
- An empty title is rejected as an invalid report.
- A title change does not make a verdict stale. Logs written before this change still load.

Out of scope: editing a title by hand (already works), retitling outside triage, asking the reporter to approve a title.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `triage`: the issue format keeps the original title, and what triage writes includes the title.

## Impact

- `src/report.rs`, `src/triage.rs`, `briefs/triager.md`, `skills/triage-issue/SKILL.md`
- `openspec/specs/triage/spec.md`, `docs/concepts.md`
- No UI change: the page only reads the verdict's state.
