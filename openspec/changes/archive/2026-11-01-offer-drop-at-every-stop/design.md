## Approach

`Choices` in `AgentPanel.tsx` repeats the Drop button and its confirm in the failed and the stop branches, and the `ask` and no-stop branches return early without either. Pull the confirm into one small `DropConfirm` piece and the button into one `dropButton`, and render both in every branch, so each stop reuses the same copy and the `drop` mode state.

Drop is the quiet, ghost-styled button after the other choices, as at Approve today. Failed keeps its outline Drop beside Resume. `Actions` already hides all choices while `run.driven`, which covers the lock, so no new running check is needed.

The early returns for `ask` and no stop become the same column layout as the other branches so the confirm has somewhere to open.
