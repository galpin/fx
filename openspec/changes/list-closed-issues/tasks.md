## 1. Fetch closed issues

- [ ] 1.1 Make the fake `gh` in `examples/fake_gh.rs` honour `--state closed`, returning issues whose state is closed, and keep open as the default
- [ ] 1.2 Add an optional `closed_at` to `Issue` and let `Gh::list` take the state, asking for `closedAt` when closed; name the state in the 200-issue notice; pass open from `issues::untriaged`
- [ ] 1.3 Run `cargo test`; every existing test still passes

## 2. The option

- [ ] 2.1 Add `--closed` to `Command::Issues` in `src/main.rs` and update the command description and flag help
- [ ] 2.2 In `issues::list`, for closed issues sort by `closed_at` descending and render rows with empty status
- [ ] 2.3 Add tests in `tests/foundation.rs`: closed replace open and order by closing date; no status text on a closed issue without a verdict; `fx triage --all` skips a closed untriaged issue
- [ ] 2.4 Update the `fx issues` section of `README.md`
- [ ] 2.5 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`
