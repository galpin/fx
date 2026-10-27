## 1. Settings carry role defaults and limits

- [x] 1.1 Make `roles::all()` available outside tests; build `roles` and `limits` in `settings::defaults()`; add `limits` to `Settings`; reject `roles.builder.tier` and limits below 1. Test the merge replaces `skills`.
- [x] 1.2 Add the load-time check that each role's skills include every bundled skill its prompt names; replace the guard test with a load test for a missing skill.

## 2. One skill lookup

- [x] 2.1 Add `skills::resolve` (project folders, then bundled, error naming both); make `for_role` and the load check use it. Replace `bot::project_skills` with the role's settings skills plus `verify` where `verify_skill`. Test a project `tdd` shadowing the bundled one and an unknown name.

## 3. Limits from settings

- [x] 3.1 Replace `MAX_FIXES` and `BUDGET` with `limits.fixes` and `limits.lead_steps` through `fold`, `Change::tools` and `drive.rs`; update their tests, including a limit of 1.

## 4. Show it

- [x] 4.1 `fx settings` goes one level deeper for `roles` and `limits`, with the file of each value.
- [x] 4.2 `fx roles` lists merged tier and skills and a limits line; `fx roles <role>` prints front matter from the merged values, then the prompt.

## 5. Docs

- [x] 5.1 Update `docs/concepts.md` (lines 5, 457, 519 settings section, 611) and `README.md` (lines 55, 352) for replace, `roles` and `limits`.
- [x] 5.2 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
