# fx ui — kickoff bundle

Everything needed to start building the `fx ui` front end from the prototype, inside the `factory` repo, with Claude Code.

## What's here

| Path | What it is |
|---|---|
| `KICKOFF.md` | The prompt to give Claude Code. Start here. |
| `design/handoff.md` | The design language: tokens, type, spacing, motion, colour rules, glossary, keymap, behaviour at scale. |
| `design/feature-inventory.md` | Every prototype feature, tagged Design / Pattern / Simulated / Out of scope, with open questions. |
| `design/architecture.md` | A proposed, deliberately simple shape for the binary, server, API and front end. To be validated against the code. |
| `design/openspec-plan.md` | The proposed order of OpenSpec changes and the conventions each proposal follows. |
| `design/tokens.css` | Catppuccin Latte/Mocha as shadcn variables, plus the few extra tokens. The single source of truth for colour, shadow and motion. |
| `design/prototype/` | The prototype source (read-only reference) and a guide to reading it. |
| `skill/design-language/` | A Claude Code skill and a dependency-free check script that keep changes consistent with the design language. |

## How to use it

1. From the repo root: `unzip ~/Downloads/ui-kickoff.zip -d docs` (creates `docs/ui-kickoff/`).
2. Run `claude` and say: "Read `docs/ui-kickoff/KICKOFF.md` and follow the prompt in it." 
3. Claude Code does the gap analysis and **stops** with questions. Answer them.
4. It then installs the docs and the skill, writes the OpenSpec change list, and **stops** for your approval before the first change.
5. Once Phase 2 is done, `docs/ui-kickoff/` can be deleted; everything it needs lives in `docs/design/` and `.claude/skills/`.

## The one rule

Keep everything as simple as possible. One binary, one local server, one page, the fewest endpoints that work. When in doubt, leave it out and note it.
