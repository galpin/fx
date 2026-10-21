## 1. Open the issue

- [x] 1.1 In `src/gh.rs`, add `Gh::browse(&self, number: u64) -> Result<()>` calling `self.issue("view", number, &["--web"], None)`, next to `assign_me`. Verify: `cargo build` passes.
- [x] 1.2 In `src/main.rs`, add `/// Open the issue on GitHub in your browser` `Open { issue: u64 }` to `Command`, and a match arm in `run` that calls `ctx.gh.browse(issue)`. Verify: `cargo run -- --help` lists `open` with that description.

## 2. Document it

- [x] 2.1 In `README.md`, add a `| [`fx open 12`](#fx-open) | open #12 on GitHub in your browser |` row to the command table, and a short `### fx open` section after `fx drop` saying it runs `gh issue view 12 --web`, which opens the default browser. Verify: the README command list includes `fx open` and the anchor resolves.

## 3. Check

- [ ] 3.1 Run the project's checks (`cargo test`, `cargo clippy`, `cargo fmt --check`). Verify: all pass and `Cargo.toml` is unchanged.
