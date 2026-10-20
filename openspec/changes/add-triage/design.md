## Decisions

- **Reports are a fenced JSON block** at the end of the bot's last reply, as in the prototype. factory parses the last ```` ```json ```` block on lines of its own, checks it, and sends a bad one back once with the error. Simple, and it works with any agent.
- **Skills are paths in the brief.** The brief lists each skill's `SKILL.md` path and tells the bot to read and follow them. Every agent can read a file; not every agent loads skills the same way.
- **Bundled skills ship inside the binary** with `rust-embed`, from `skills/` in this repository, with their licences in `skills/NOTICE.md`. They are written once to `~/.factory/skills/<hash>/`, keyed by a hash of their contents so a changed skill is written afresh.
- **Briefs are Markdown files** in `briefs/<role>.md` with `{{name}}` placeholders, embedded in the binary. A draft per role, to improve with use.
- **Triage runs in the repository root, read-only by instruction.** It runs on `standard` unless `roles.triager.tier` says otherwise. Defaults by role: the scribe on `cheap`, the lead on `strong`, every other role on `standard`.
- **The body is rewritten** into the issue format, starting `<!-- fx:issue v1 <kind> -->`, with the original in a collapsed `<details>` section. A body that already has that section keeps its original.
- **The basis** is the body after the rewrite plus the comments of people, so factory's own edit and comment don't make the verdict stale. factory's comments end with a marker line so they can be told apart.
