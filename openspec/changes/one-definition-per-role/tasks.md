## 1. Loader

- [x] 1.1 Add `serde_yaml_ng` to `Cargo.toml`, pinned exactly; add `InitChecks` and `InitVerifySkill` to `Role` (serialised `init-checks`, `init-verify-skill`)
- [x] 1.2 `git mv briefs roles`, rename each file to its role and add front matter (verifier-init → init-checks, verifier-skill → init-verify-skill; skills as in the old `bundled()`, with the verifier split per the issue); bodies unchanged
- [x] 1.3 Add `src/roles.rs`: embed, parse, strict validation, `get(role)`, stage table; tests that every role loads, every skill exists, and every backticked bundled skill in a prompt is in `skills`

## 2. Use it

- [x] 2.1 `skills.rs`: drop `bundled()`; `for_role` reads the definition's skills; delete `skills/maintain-verification-skill`
- [x] 2.2 `bot.rs`: `tier` falls back to the definition; `skill_list` uses `verify_skill`; rename `Job.brief` to `prompt`
- [x] 2.3 `drive.rs`, `triage.rs`, `init.rs`: use the definition's prompt and `read_only`; init uses `InitChecks` and `InitVerifySkill`; remove the constants and every "brief"
- [x] 2.4 Test an old `verifier` cost entry still parses; run `cargo test`

## 3. Show it

- [x] 3.1 `fx roles` and `fx roles <name>` in `main.rs`/`roles.rs`, with CLI tests for the list, one role and an unknown name
- [x] 3.2 `docs/concepts.md`: split the roles table, drop the lead-skill line and the `maintain-verification-skill` mentions, add `fx roles`; fix `AGENTS.md`; confirm `grep -ri brief src docs AGENTS.md` is empty
