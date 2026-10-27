## Why

A role's tier and skills sit in `roles/<name>.md`, and settings can only add skills to them. The fix and lead limits are constants in `change.rs`. So `fx settings` cannot show what fx will do, and a project cannot drop a skill it doesn't want.

## What Changes

- The role files become the factory layer of settings: `roles.<role>.tier` and `roles.<role>.skills`. `read_only`, `verify_skill` and the prompt stay in the file.
- **BREAKING**: `roles.<role>.skills` replaces the role's skills instead of adding to them. A project that listed extra skills now lists the bundled ones too.
- A skill name is looked up in the project's skill folders, then the bundled skills. An unknown name is an error naming where fx looked.
- A role's skills must include every skill its prompt names in backticks, checked when settings load. `roles.builder.tier` is an error.
- New `limits.fixes` (2) and `limits.lead_steps` (6), each at least 1, replace `MAX_FIXES` and `BUDGET`.
- `fx settings` shows `roles` and `limits` one level deeper, each value with its file. `fx roles` shows the merged tier and skills and a line for the limits.
- `docs/concepts.md` and `README.md` say a project replaces the skills.

## Capabilities

### Modified Capabilities
- `settings`: new keys `limits` and role defaults, the skill and tier rules, and the deeper `fx settings`.
- `bots`: skills are replaced, not added to; one lookup order; required skills.
- `change`: the fix and lead limits come from settings.
- `cli`: `fx roles` shows merged settings and the limits.

## Impact

`src/settings.rs`, `src/skills.rs`, `src/roles.rs`, `src/bot.rs`, `src/change.rs`, `src/drive.rs`, `docs/concepts.md`, `README.md`. Existing settings that add skills lose the bundled ones until they list them.
