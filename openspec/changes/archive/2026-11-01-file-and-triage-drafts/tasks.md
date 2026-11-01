## 1. Rules per item state

- [x] 1.1 `src/explore.rs`: `Breakdown` holds pending edits and removals; `apply` takes the filed list and replaces `check` with the per-state rules. Unit tests, one per row: Later line, draft, waiting filed (edit and remove held as pending), queued, running, merged, closed (unknown).
- [x] 1.2 `Session::state` marks filed entries `edited` or `removed`, and `readOnly` unless waiting. The first prompt already lists filed states; add a test that it lists a merged, a queued and a waiting sub-issue.
- [x] 1.3 Test in `src/parent.rs` that merged sub-issues with no Later lines read "All merged · close it" and that a Later line stops it.

## 2. File and triage

- [x] 2.1 `src/explore.rs`: `Session::file` refuses with `Busy` while busy, sets busy with activity "Filing" and runs the steps on a thread: create and attach each draft (out of Next as attached), `parent::render` to the body, apply re-checked pending changes (`edit_title`, `edit_body`, `drive::close`), `triage::triage` each new and edited number, stop at the first error. Push a `factory` chat message and the note for the next prompt.
- [x] 2.2 `src/api.rs`: `POST /api/issues/{n}/explore/file`, 404 with no session, 409 on `Busy`.
- [x] 2.3 Sandbox test in `tests/ui.rs` with the fake gh and a scripted agent: drafts become ordered sub-issues, parent body written, an edit and a removal applied, triage run on the new and edited issues, drafts cleared, and the next prompt names the new numbers. Test a failing create leaves the first filed and the second a draft, and a sub-issue queued after its edit is reported and unchanged.

## 3. The page

- [x] 3.1 `ui/src/lib/explore.ts`, fixtures and `Breakdown.tsx`: `edited`/`removed` types and marks; muted `factory` messages in `ExploreChat.tsx`; story for both.
- [x] 3.2 `Explore.tsx`: enable the button, post to `/file`, disable while busy; test for the call.

## 4. Checks

- [x] 4.1 `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `just ui-test`, `just design-check`, `openspec validate file-and-triage-drafts --strict`.
- [x] 4.2 Add the line to `Unreleased` in CHANGELOG.md under Added, ending `(#150)`.
