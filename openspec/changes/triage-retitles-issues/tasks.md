## 1. Report

- [x] 1.1 Add `title: Option<String>` (serde default) to `Verdict` in `src/report.rs`, and reject a blank title in `Verdict::check()`.
- [x] 1.2 Tests: a verdict with a title, one without, a blank title rejected, and an old logged verdict without the field still loads.

## 2. Triage writes

- [x] 2.1 In `triage()` set the title with `gh.edit_title` beside the body write, skipping a title equal to the current one.
- [x] 2.2 Make `canonical()` record the replaced title as `**Title:** …` in the Original issue section, adding it once and never overwriting one.
- [x] 2.3 Tests: the title line on first retitle, added to an existing section, kept on a second retitle; no title write without a title.

## 3. Brief, skill, docs

- [ ] 3.1 Add `"title"` to the JSON block in `briefs/triager.md`, with its rules; add when-to-propose guidance to `skills/triage-issue/SKILL.md`.
- [ ] 3.2 Update `docs/concepts.md` (Triage list, Issue format, what factory writes to an issue).
- [ ] 3.3 Run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`.
