## 1. Core

- [ ] 1.1 Add `Event::MergeStarted` (`merge_started`) in `src/log.rs`, and `Next::Merging` with its name in `src/change.rs`; fold the event to it. Test the fold: `merge_started` then `merged`, and `merge_started` then a failed check and then `failed`.
- [ ] 1.2 In `Steps::land` (`src/merge.rs`), log `merge_started` before the fetch unless already merging.
- [ ] 1.3 In `src/drive.rs` and `src/api.rs`, let `drive::merge`, `decide(Merge)` and the API check accept `Next::Merging`; make `drive()` call `land` for it, and skip `publish`. Test that an interrupted merge is carried on by `fx merge` without the prompt.

## 2. UI

- [ ] 2.1 Change `stateOf` in `ui/src/lib/runs.ts` and add `merging` to `doing`. Add `ui/src/lib/runs.test.ts` covering `needsYou`, `working` and `stateOf` for each row of the table, and for a merging change that is not driven (`Stopped`).

## 3. Docs

- [ ] 3.1 Add a Fixed line to `CHANGELOG.md` ending `(#134)`. Check `docs/concepts.md` and the README for the event list and fix them if they disagree.
- [ ] 3.2 Run `cargo test`, `cargo clippy -- -D warnings`, `just ui-test` and `just design-check`.
