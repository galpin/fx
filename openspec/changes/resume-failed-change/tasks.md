## 1. The event and its fold

- [x] 1.1 `src/log.rs`: add `Event::Resumed { notes }`; `src/change.rs`: fold it as in the design; tests for a build failure (lead, notes as trouble, fresh budgets) and a proposal failure (propose with notes, retry count unchanged).
- [x] 1.2 `src/drive.rs`: `Decision::Resume(String)`, accepted only at `Next::Failed`; a `describe` line for `Resumed`; test that the issue is relabelled `fx: building` or `fx: proposing`.

## 2. The CLI

- [x] 2.1 `src/drive.rs`/`src/main.rs`: `fx go N` on a failed change shows the reason and asks r/o/d/l; resume asks for notes; no terminal keeps today's bail. Tests with a scripted terminal where one exists.
- [x] 2.2 `src/issues.rs`: `failed · fx go N`, with its test.

## 3. The server and UI

- [x] 3.1 `src/api.rs`: accept `"resume"` with `needs("notes")`, log it and start the change; test.
- [x] 3.2 `src/ui.rs` test: a failed change is live and `fill` never starts it.
- [x] 3.3 `ui/src/components/AgentPanel.tsx`: Resume beside Drop with a notes field as Revise; `ui/src/lib/events.ts`: describe `resumed`; `Floor.test.ts`: a failed change is shown as failed and not driven. Run `just design-check` and `just ui-test`.

## 4. Docs

- [x] 4.1 `docs/concepts.md`: resume with `fx go` and the UI; `resumed` in the log and the lead's trouble.
- [x] 4.2 Run `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt`.
