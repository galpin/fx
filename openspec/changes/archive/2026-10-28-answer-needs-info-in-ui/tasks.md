## 1. Comment

- [x] 1.1 Move the comment building out of `answer_questions` in `src/main.rs` into `triage.rs`; test the two-question output.

## 2. API

- [x] 2.1 Add `questions` to the `GET /api/issues` rows from the latest `Triaged` event when the phase is needs info.
- [x] 2.2 Add `POST /api/issues/:n/answers`; refuse a wrong count; test with the fake `gh`.

## 3. UI

- [x] 3.1 Add `questions` to the `Issue` type and a needs-info fixture; build the questions form in the issue reader (radios, recommended marked, text box for open questions); add a gallery story; vitest the submit flow; run `just design-check`.

## 4. Specs

- [x] 4.1 Run `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt`, `just ui-test`.
