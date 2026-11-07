## Why

Agents in an fx repository edit code directly because nothing tells them fx exists. #234 made the loop drivable without a held prompt (`fx go --approve`, `fx merge --yes`, `--json`), so a skill can now teach it, and say what stays with the person.

## What Changes

- Add `skills/fx/SKILL.md`: when to use fx, the add-to-merge loop, reading state, rules, and failures. It names only commands and flags that exist. `fx add` takes free text, so the skill tells the agent to write the goal, done-when and out-of-scope into the idea. Transcripts are under `~/.factory/<owner>__<name>/transcripts/<issue>/`.
- `fx init` offers to write the skill to `.claude/skills/fx/`, copied from the copy embedded in the binary, with no bot run.
- `fx init` adds a two-line pointer to the skill in `AGENTS.md`, creating the file if absent, and skips it when the pointer is already there.
- Accepting commits the skill and `AGENTS.md` with the rest of init. The offer is recorded in settings as `fxSkill`, so a decline is not asked again.

## Capabilities

### Modified Capabilities

- `init`: the fx skill offer, the `AGENTS.md` pointer, and the setup commit's file list.
- `settings`: the known keys gain `fxSkill`.

## Impact

`skills/fx/SKILL.md` (new), `src/init.rs`, `src/settings.rs`, `openspec/specs/init/spec.md`, `openspec/specs/settings/spec.md`, `CHANGELOG.md`.
