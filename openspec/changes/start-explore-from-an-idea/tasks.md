## 1. Sessions without an issue (backend)

- [x] 1.1 Add `Key`, change `Driver.explores` and `explores()`, `open`, `close`, `existing` to take it, and add `State.number`, `State.title` and the draft counter. `cargo test` still passes with only issue keys in use.
- [x] 1.2 Add `Action::SetTitle`, applied and refused as in the spec, with tests in `explore.rs` for both.
- [x] 1.3 Add `explore::begin(driver, idea)` for a draft session, with the no-issue prompt: `{{subject}}` in `roles/explorer.md`, `set_title` in its action list, and `prompt()` choosing the text. Test the prompt for a draft with and without an idea.
- [x] 1.4 Make `run` take the issue from the session when it ends (parent's number or 0), name the transcript by key, and have `answered` skip `filed()` without a parent. Test that a discarded session writes one issue-0 explore cost and no `gh` write, using the fake `gh`. Add an issue-0 explore line to `tests/fixtures/costs.jsonl` and `events.jsonl`, and check `fx costs` and the API readers handle it.

## 2. Creating the parent on filing

- [x] 2.1 In `file_changes`, create the parent first when there is no number: blank-title refusal, create, set the number, move the session to `Key::Issue`, rename the transcript, label. Test the order with the fake `gh` (create, label, then the drafts), the no-drafts case, the no-title case, and filing twice.
- [x] 2.2 Add the routes `POST /api/explore`, and `/api/explore/{key}` for `GET`, `messages`, `file` and `DELETE`, with the state's `key`, `title` and `number`. Test through the API, including that the issue route returns the same session once the parent exists.

## 3. The page

- [x] 3.1 Explore button beside New issue, the add bar's "Explore '…'" row, `Explore` taking a route, the header title or "New exploration", switching routes when `number` appears and reloading the list, and the "Discard this exploration?" dialog. Tests in `ui/src/components/Explore.test.tsx` for start, header title and the dialog; add a fixture to `ui/src/lib/fixtures.ts` and the gallery. Run `just ui-test` and `just design-check`.

## 4. Docs

- [ ] 4.1 Describe starting from scratch in `docs/concepts.md` and `docs/design/README.md`, and add an Added line ending `(#169)` to `CHANGELOG.md`. Run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, and `openspec validate start-explore-from-an-idea --strict`.
