## 1. Open a pull request

- [x] 1.1 Add a `Gh` method that runs `gh pr view <url> --repo <repo> --web`.
- [x] 1.2 Make the fake `gh` accept `pr view <url> --web`, record the call and succeed.

## 2. The shared choice

- [x] 2.1 Add a `Steps` helper that wraps `out::choose`, inserts `open` second when `change.pull` is set, and on `o` opens the pull request (showing a failure) and asks again.
- [x] 2.2 Use it for `Merge?` in `src/merge.rs` and for `Approve?` and `Go on?` in `src/drive.rs`. Leave `fx init` and the lead's questions alone.
- [x] 2.3 Add tests in `tests/change.rs` with `fx_typing`: `o` then `l` at `Merge?` shows two prompts and records the `pr view --web` call; no `[o]pen` without a pull request; `Approve?` and `Go on?` list it.

## 3. Docs

- [x] 3.1 Update the prompts in `README.md` (`Approve?`, `Go on?` and both `Merge?`), saying what `open` does.
- [x] 3.2 Run `cargo test` and `openspec validate open-pull-request-from-confirmations --strict`.
- [x] 3.3 Extend the `change` delta with `Skipping approval` and `The fixed stages`, and update the quoted `Approve?` and `Merge?` prompts in `docs/concepts.md`.
