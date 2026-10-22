## Decision

Add one function in `src/issues.rs`, `triaged_on_github(issue)`, true when the trimmed body starts with the marker, or the issue has any `fx:` phase label, `duplicate` or `wontfix`. `triage.rs` already owns the marker, so export it from there.

`standing` and `waiting_for_triage` both ask "is there a verdict?" the same way today (`verdict_basis(events).is_none()`). Change both to `verdict_basis(events).is_none() && !triaged_on_github(issue)`, so `fx issues` and `--all` keep agreeing. In `standing`, a logged basis is compared as before; with none logged and a GitHub verdict, the status is empty (not stale, since there is no basis to compare).

## Alternatives

- Judge staleness from comment times against the last `<!-- fx -->` comment. Rejected: more code and a new rule for a case where the person can simply re-run `fx triage`.
- Write the basis to GitHub. Rejected: a new format for something the labels already say.
