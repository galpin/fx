## Decision: hide on stale, do not triage again

Two fixes were open: triage again after the answers POST, or hide the questions once the verdict is stale. This change hides them.

- The `ui` spec says answering leaves the label and verdict as they are, and a triage run takes an agent call the person did not ask for. Hiding changes neither.
- `issues::standing` already compares the stored `basis` of the latest `Triaged` event with `triage::basis(issue)` and calls a mismatch stale. The answers comment is not signed, so it enters the basis. Reusing that check needs no new state, and it also hides questions after a manual comment that answers them.
- Cost: any new comment or edit hides the questions until the issue is triaged again, and the issue reads `stale · fx triage <n>`. Triage's verdict was made on older text, so asking its questions again would be wrong anyway.

Extract the check from `standing` into one function in `issues.rs` that `standing` and `list` both call.
