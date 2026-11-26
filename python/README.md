# fx-skills

Puts the fx skill in a repository, for Claude Code, Codex and OpenCode, and creates the GitHub labels it uses.

```bash
uvx --from "git+https://github.com/galpin/factory#subdirectory=python" fx-skills init
```

Run it at the root of a repository whose `origin` is on GitHub, with [`gh`](https://cli.github.com/) signed in. It:

1. copies the `fx` skill into `.agents/skills/`, replacing an older copy and nothing else;
2. links every skill in `.agents/skills/` into `.claude/skills/`, because Claude Code reads only that folder, and lists the links in `.gitignore`;
3. creates the `fx:` stage labels and the kind labels that are missing on GitHub.

It commits nothing. Run it again to update the skill. `fx-skills link` does step 2 alone, after you add a skill to `.agents/skills/`.

Each agent then runs fx's actions the same way, with its own sign for a skill:

| Claude Code | Codex | OpenCode |
| --- | --- | --- |
| `/fx issues` | `$fx issues` | `@fx issues` |

The actions are `new-issue <idea>`, `triage <issue>`, `go <issue>`, `issues`, `open-issue [issue]`, `drop [issue]` and `check`; `open-issue` and `drop` take the current worktree's issue when given none. Asking in words, such as "start issue 43", works too.

## What else fx needs

fx uses other people's skills and tools rather than copying them. `fx check` shows which of these each of your agents can see, and exits with an error while any is missing.

| Skill | From | What fx uses it for |
| --- | --- | --- |
| `create-verification-skill` | pstack | writes the project's `verify` skill, which lets an agent drive your app to prove a change works |
| `no-comments` | pstack | the change agent removes needless comments before review |
| `unslop` | pstack | the change agent cuts AI tells from the prose it wrote before review |
| `ponytail-review` | ponytail | the review: is the change correct, safe, tested, and no bigger than it needs to be |
| `openspec-propose`, `openspec-apply-change`, `openspec-verify-change` | OpenSpec | proposals before building, and checking the build against its proposal |

Install them for every project with the [skills CLI](https://github.com/vercel-labs/skills), which needs Node.js 22.20 or later. It sends anonymous usage data unless `DO_NOT_TRACK=1` is set. Choose your agents at its prompt, or pass `-a claude-code`, `-a codex` or `-a opencode`.

```bash
npx skills add painhardcore/pstack@v1.2.1 --skill '*' -g
```

```bash
npx skills add DietrichGebert/ponytail --skill ponytail-review -g
```

[painhardcore/pstack](https://github.com/painhardcore/pstack) is a fork of [Cursor's pstack](https://github.com/cursor/plugins/tree/main/pstack) that works in Claude Code, Codex and OpenCode. The pstack workflow skills load each other, so install all of it, as above. [ponytail](https://github.com/DietrichGebert/ponytail) also comes as a plugin for Claude Code and Codex, with hooks fx doesn't need; either way is fine.

OpenSpec's skills come from its own CLI, in each repository:

```bash
npm install -g @fission-ai/openspec
```

```bash
openspec init
```

The tools fx runs are `git`, [`gh`](https://cli.github.com/) (signed in), herdr-core's `hc` for starting and watching agents, and `openspec`. `jq` is optional: without it, `fx issues` can't show each agent's state.

Once those are in place, ask your agent to run `create-verification-skill` in the repository. It writes the `verify` skill into the folder of the agent you run it in; move it to `.agents/skills/` and run `fx-skills link` so every agent finds it.
