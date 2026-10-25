## Decisions

- **`Verdict.title: Option<String>` with `#[serde(default)]`.** Old logged verdicts have no field and load as `None`. `check()` rejects `Some` of an empty or blank string. Any state may carry a title, since the title is independent of the body.
- **The write sits beside the body write in `triage()`,** after `bot::run` returns the checked verdict, using the existing `gh.edit_title`. Nothing is written before then, so an interrupted triage leaves the issue unchanged. A title equal to the current one is skipped.
- **The original title goes in the Original issue section** as a first line `**Title:** <old title>`. `canonical()` gets the title being replaced. When it creates the section it includes the line. When the section already exists without a title line (an earlier triage left the title alone), it adds the line once. A section that already has one is untouched, so the reporter's first title survives repeated retitling.
- **No change to `basis()`,** which reads only the body and people's comments, so a retitle never makes the verdict stale. A person editing the title after triage is likewise not stale, as today.
- **The verdict comment does not mention the title.** The title change is visible in GitHub's issue timeline, and the original is in the body.
- **No UI change.** `ui/src/lib/events.ts` reads only `verdict.state`.
