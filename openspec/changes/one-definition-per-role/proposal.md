## Why

A role is defined in six places: its prompt in `briefs/` and a constant, its skills in `skills::bundled()`, its tier in `bot::tier`, its read-only flag at each call site, the verify-skill special case in `bot::skill_list`, and its purpose only in `docs/concepts.md`. Nobody can see what a role is without reading the code, and the next change, moving role defaults into settings, needs one definition to replace.

## What Changes

- Each role is one compiled-in file, `roles/<name>.md`, replacing `briefs/`. Front matter holds `role`, `tier`, `read_only`, `verify_skill` and `skills`; the body is the prompt, unchanged.
- One module loads them and gives call sites a role's whole definition. It replaces `skills::bundled()`, the tier default in `bot::tier`, the `read_only` literals, the verify-skill special case in `bot::skill_list` and the prompt constants. A YAML parsing crate is added.
- **Behaviour change:** the verifier is split into three roles, `verifier` (the verify step), `init-checks` and `init-verify-skill`, each loading only the skills its job uses. Today every verifier session loads all five. `roles.verifier.*` settings now mean the verify step only. Old cost entries keep `verifier` and still parse.
- `maintain-verification-skill` is removed from the bundled skills and its directory is deleted.
- The word "brief" is dropped from code, tests, docs and output.
- New `fx roles` lists every role in run order; `fx roles <name>` prints one definition.
- `docs/concepts.md`: roles table split into change roles and init roles, the "factory's own lead skill" line dropped, `fx roles` added to the commands.

## Impact

- Code: `src/roles.rs` (new), `src/skills.rs`, `src/bot.rs`, `src/drive.rs`, `src/triage.rs`, `src/init.rs`, `src/report.rs`, `src/main.rs`, `Cargo.toml`.
- Files: `roles/*.md` (moved from `briefs/`), `skills/maintain-verification-skill/` deleted.
- Docs: `docs/concepts.md`, `AGENTS.md`.
- Specs: `bots`, `cli`.
- Out of scope: role defaults in settings, editable prompts, making `roles.builder.tier` an error.
