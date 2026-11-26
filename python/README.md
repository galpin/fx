# fx-skills

Puts fx's agent skills in a repository, for Claude Code, Codex and OpenCode, and creates the GitHub labels they use.

```bash
uvx --from "git+https://github.com/galpin/factory#subdirectory=python" fx-skills init
```

Run it at the root of a repository whose `origin` is on GitHub, with [`gh`](https://cli.github.com/) signed in. It:

1. copies the `fx` and `create-verification-skill` skills into `.agents/skills/`, replacing older copies of those two and nothing else;
2. links every skill in `.agents/skills/` into `.claude/skills/`, because Claude Code reads only that folder, and lists the links in `.gitignore`;
3. creates the `fx:` stage labels and the kind labels that are missing on GitHub.

It commits nothing. Run it again to update the skills.

Each agent then runs fx's actions the same way, with its own sign for a skill:

| Claude Code | Codex | OpenCode |
| --- | --- | --- |
| `/fx issues` | `$fx issues` | `@fx issues` |

The actions are `new-issue <idea>`, `triage <issue>`, `go <issue>`, `issues`, `open-issue [issue]` and `drop [issue]`; the last two take the current worktree's issue when given none. Asking in words, such as "start issue 43", works too.

Then ask your agent to create the verification skill, which lets agents drive your app to prove a change works: `/create-verification-skill` in Claude Code, `$create-verification-skill` in Codex.

`fx-skills link` does step 2 alone, after you add a skill to `.agents/skills/`.
