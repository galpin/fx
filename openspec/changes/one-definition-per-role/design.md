## Context

`Role` (`src/report.rs`) keys `settings.roles` and cost entries. Prompts are `include_str!`'d, skills come from `rust_embed` over `skills/`.

## Decisions

- **Loader:** `src/roles.rs` embeds `roles/` with `rust_embed`, splits the `---` front matter from the body, and parses the front matter with `serde_yaml_ng` (maintained fork of the archived `serde_yaml`; pinned exactly like the other dependencies). Structs use `deny_unknown_fields` and no defaults, and `tier` is an enum, so a missing key or typo fails a test that loads every role. `roles::get(role) -> &'static Definition` with `tier`, `read_only`, `verify_skill`, `skills`, `prompt`.
- **Tier:** `tier` is `cheap | standard | strong | proposer`. `proposer` is only valid for the builder and means the tier the proposer picked; the call site that already resolves that keeps doing so. `bot::tier` returns the settings override, else the definition's tier.
- **Role names:** `Role` gains `InitChecks` and `InitVerifySkill`, serialised `init-checks` and `init-verify-skill` so the file name, `fx roles` name, cost entry and `roles.<name>` setting key all agree. `Verifier` stays, so old cost entries parse. Init roles use stage `init`.
- **Verify skill:** `bot::skill_list` appends `settings.verify` when the definition's `verify_skill` is true (proposer, verifier). `init-verify-skill` does not, since it is writing it.
- **Job:** `Job.brief` becomes `Job.prompt`; call sites build `read_only` from the definition.
- **Skills test:** for each role, every backticked token in the prompt that names a directory in `skills/` must be in that role's `skills`. Other backticked tokens are ignored.
- **`fx roles`:** one row per change role in run order (triager, proposer, builder, verifier, reviewer, lead, scribe), then an "init" section with `init-checks`, `init-verify-skill`. Columns: stage, tier, models (from `tiers`, in the order tried, shown for the effective tier), skills. A role with several stages (builder: build, fix) shows them comma-separated. The builder's tier shows `proposer`. Stage comes from a static table beside the loader, not the definition file. `fx roles <name>` prints the file's front matter then its prompt; an unknown name is an error listing valid names.
- **Behaviour note:** init previously used `roles.verifier.tier`; it now uses its own roles' tiers (both `standard`).
