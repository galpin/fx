## 1. The skill

- [x] 1.1 Write `skills/fx/SKILL.md`: when to use fx, the loop, reading state, rules, failures. Check each command and flag against `fx --help` and the subcommands' help.
- [x] 1.2 Add a test that every `fx` command the skill names exists in the CLI definition.

## 2. Settings

- [x] 2.1 Accept `fxSkill` (string or null) in `src/settings.rs`, beside `verify`.

## 3. Init

- [x] 3.1 Add `fx_skill` to `Missing` (true when `fxSkill` is unset) and `Accepted`, with tests like those for `verify`.
- [x] 3.2 Offer it in `setup`. On yes, write the embedded `fx/SKILL.md` to `.claude/skills/fx/` in the setup worktree and add the `AGENTS.md` pointer unless already present; on no, record `null`.
- [x] 3.3 Write `fxSkill` in `write_settings`, and commit `.claude/skills/fx` and `AGENTS.md` when accepted.
- [x] 3.4 Test the pointer: added once, kept on a rerun, appended to an existing `AGENTS.md`.

## 4. Docs

- [x] 4.1 Update the init and settings specs from the deltas, and add the `CHANGELOG.md` line under Added `(#235)`.
