## Context

`roles::get` holds each role file. `bot::tier` and `bot::project_skills` already read `settings.roles`, and `skills::for_role` joins bundled and project skills. `change::fold` is pure and uses `MAX_FIXES`; `BUDGET` is read by `Change::tools` and `drive.rs`.

## Decisions

- **Factory layer from the role files.** `settings::defaults()` builds `roles` from `roles::all()`: `{ "<role>": { "tier": ..., "skills": [...] } }`, leaving `tier` out for the builder. `roles::all()` loses its `cfg(test)`. The existing merge then does the replace: objects merge by key, the `skills` array is replaced. `limits` joins the defaults as `{ "fixes": 2, "lead_steps": 6 }`.
- **`Settings` gains `limits`** and `RoleSettings` drops its `Default`; every role is present after merge, so `skills` is required and `tier` stays optional. Load rejects `roles.builder.tier` with "the proposer picks the builder's tier", and a limit of 0 as `limit` is today.
- **Verify stays separate.** `bot::skills(ctx, role)` returns `roles.<role>.skills` plus `settings.verify` when the file's `verify_skill` is set. `fx roles` and `skill_list` both use it, replacing `project_skills`.
- **One lookup.** `skills::resolve(project, name)` tries `PROJECT_DIRS`, then the installed bundled folder, and bails naming both. `for_role` maps names through it. `installed()` needs the project home, so the load-time check cannot write files: at load, a name is accepted if it is bundled (`Bundled::get`) or found in `PROJECT_DIRS`; resolving to a path happens at run time. Both share one `exists` helper so the order cannot drift.
- **Required skills at load.** Move the guard test's rule into `settings::load`: split the prompt on backticks and, for each name that is a bundled skill, require it in the role's `skills`. The error names the role, the skill and the settings keys. Keep the bundled-only filter, since prompts also backtick things that are not skills. Keep `every_role_skill_is_bundled` as a test over the factory layer.
- **Limits reach the pure code** as arguments: `fold(events, verify, checkpoint, limits)` and `Change::tools` takes the lead budget. `BUDGET` and `MAX_FIXES` go; `drive.rs` reads `settings.limits.lead_steps`.
- **`fx settings` depth.** In `settings::show`, keys `roles` and `limits` print one row per child (`roles.builder`, `limits.fixes`), then for roles one per `tier` and `skills`, each with the file of the last layer that set it. The factory layer's file is "factory's default"; role defaults read from `roles/` say so the same way.
- **`fx roles <role>`** prints front matter rebuilt from the merged tier and skills, then the prompt. The list row uses the merged skills and adds a `limits` line.

## Risks

- A project that adds skills now drops the bundled ones. Intended, and called out in docs.
- Settings loaded in tests with a hand-built `Project` still work: the check reads only embedded files and the project's folders.
