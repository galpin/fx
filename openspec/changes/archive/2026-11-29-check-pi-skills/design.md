## Decisions

- **Packages are searched, not parsed.** pi takes a package's skills from `pi.skills` in its `package.json`. Rather than read it, `check` looks for `*/skills/<name>/SKILL.md` under `~/.pi/agent/git` and `~/.pi/agent/npm`, as it does under Claude Code's and Codex's plugin folders. pstack, ponytail and fx all keep their skills in a `skills` folder, so this finds them.
- **Settings are not read.** pi's settings can add skill folders. `check` ignores them; a skill found only there shows as missing. Reading them needs a JSON parser fx doesn't require.
- **Project folders are the repository's root.** pi reads `.pi/skills` and `.agents/skills` from the working directory up to the repository root. `check` looks at the root, as it does for `.claude/skills`. `openspec init --tools pi` writes to the root's `.pi/skills`.
- **Columns.** An agent gets a column when its command is on PATH. With none on PATH, all three are shown, and the note says so.
- **Verify skill.** pi reads `.agents/skills`, so the hint that a verify skill is missing there names Codex and pi. No separate hint for `.pi/skills`.
