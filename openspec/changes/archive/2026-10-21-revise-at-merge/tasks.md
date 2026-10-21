## 1. Fold

- [x] 1.1 In `src/change.rs`, make the `Revised` arm after approval also set `reviewed = false` and `change.message = None`
- [x] 1.2 In `tests/change.rs`, add a test: fold a reviewed, messaged change, add `Revised`, and check it is not `Next::Merge` and has no message; then check the following events lead through verify, review and message to `Next::Merge`

## 2. Prompt

- [x] 2.1 In `src/merge.rs`, add `revise` to the `Merge?` choices and an `'r'` arm that returns `self.revise()` (make `revise` `pub(crate)` in `src/drive.rs` if needed)

## 3. Docs

- [x] 3.1 In `README.md` under `fx merge`, list `[r]evise` in the prompt and say a revision sends the change through verify, review and a fresh message again
- [x] 3.2 Run `cargo test` and the repo's checks
