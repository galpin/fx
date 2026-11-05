## Decisions

- **One summary per session.** A session that has a parent is kept under both its draft key and its issue number. The list walks the map once and skips a session already seen (`Arc::ptr_eq`), so it appears once. `key` is the issue key (`#30`) when the parent exists and the draft key (`d1`) otherwise; `number` is null until the parent exists. Sessions that are closing are left out, as `open` does.
- **Built from `Session::state()`'s fields.** `drafts` is `next.len()`. No new session state.
- **Hidden is just not shown.** The page's `exploring` state is cleared by Hide without calling `DELETE`. The explorer thread keeps running on the server, so a turn in progress finishes while the dialog is hidden.
- **Rows reopen by route.** A row with a `number` opens `issues/{n}/explore`, one without opens `explore/{key}`. The dialog's state is polled from the server, so reopening shows the whole conversation. If the session has been closed meanwhile, the next list load drops its row.
- **Refresh.** The page loads `GET /api/explore` on mount and with the other lists, and after Hide, begin, close and a parent appearing. Nothing is stored in the browser.
- **Hide vs Close.** Hide, Esc and the scrim never ask. Close keeps its confirmations for unfiled drafts and for a discarded idea.
- **Row label.** Number as `#N` when there is one, then the title, or "New exploration" when empty; then drafts ("3 drafts") when above zero, a working mark while `busy`, and `$cost`, following the Running rows.
