## 1. Setting

- [x] 1.1 Add `keepAttempts: bool` (default `true`) to `Settings` and `defaults()` in `src/settings.rs`, with a test that it layers and shows in `fx settings`

## 2. Event

- [x] 2.1 Add `head: String` (`default`, skipped when empty) to `Event::AttemptEnded` in `src/log.rs`; add a fixture line to `tests/fixtures/events.jsonl` and a missing-field test next to the existing ones
- [x] 2.2 Check `costs.jsonl` lines gain no field

## 3. Record and pin

- [x] 3.1 In `bot::run` (`src/bot.rs`), for Propose, Build and Fix after an accepted report, commit the worktree, compare `HEAD` before and after, and pass `head` to `end_attempt`; when `keepAttempts` is on and `head` is set, run `git update-ref refs/fx/<n>/<attempt> <head>`
- [x] 3.2 Remove the now-duplicate commits after the propose and build/fix runs in `src/drive.rs`
- [x] 3.3 Tests with a scripted agent: head and ref recorded; ref survives drop and merge; `keepAttempts: false` records none; a stuck attempt has none

## 4. Docs

- [x] 4.1 Describe `head` and the refs in `docs/concepts.md` (event log, near line 507) and `keepAttempts` in the settings listing
- [x] 4.2 Add an Added line to `Unreleased` in `CHANGELOG.md` ending `(#240)`
