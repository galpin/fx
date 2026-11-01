## Context

`Session::state()` returns `busy, activity, model, usd, messages, outline, next, later, filed`. A shown action carries its `tool` tag and arguments, plus `id` (and `as` for a move between lists). Only `add_issue` and some `edit_issue` carry a title; `remove_issue` and `move_issue` carry only an `id`.

## Decisions

- **Titles for actions are derived in the page.** A fold over the messages in order keeps a map id → title: `add_issue` sets it, `edit_issue` with a title replaces it, `move_issue` with `as` aliases the new id to the old title. Remove, move and edit lines read from it. This avoids a server change. An id with no known title shows the id.
- **Action lines:** `+ title`, `− title` struck through, `↓ title, now second` (position is 0-based, so ordinal is position+1; no position reads "now last"), `✎ title`. `set_outline` shows no line; the Outline tab shows it. Refusals are muted text.
- **Open state lives in `App.tsx`** as the number being explored, with its own slot beside the focused-run workspace. The workspace owns polling; it stops when unmounted. `POST` happens in the click handler; a failure shows as the app's usual error toast.
- **Unfiled drafts** means `next.length`. Closing with none calls `DELETE` at once; otherwise the dialog "Close the chat? N drafts aren't filed and will be lost." with Close and Keep chatting.
- **Send** posts `{text}` and sets a local busy until the next poll, so a double Enter cannot reach the 409. The reply box clears on send. Poll interval follows `busy` from the last state.
- **Breakdown numbering** runs through filed, then Next, then Later, as in the layout. The last-changed draft is the one touched by the latest explorer message's last add/move/edit action; it gets the selection bar. Filed sub-issues show their `state`, read-only.
- **Terminal** mounts on first show as in `Workspace.tsx`, with `route="shell"`.

## Risks

Polling replaces the whole state; the chat must keep scroll position unless the person is at the bottom.
