## Context

`Breakdown::act` knows only drafts and Later lines. `filed()` already gives each sub-issue its `parent::state`. `Session` has `busy`, and `answered` already prefixes refusals to the next prompt.

## Decisions

- **Rows by `parent::state`.** `waiting` is "filed, not queued and no change" and allows edit and remove. `queued`, `running` and `merged` are refused, each with its state in the reason. A sub-issue closed without merging is not in `filed`, so it is "there is no #N". Moving or reordering a filed id is refused: filed sub-issues are not in Next or Later.
- **Pending lives in the session.** `Breakdown` gets `edits: BTreeMap<u64, Edit>` (title, body) and `removals: BTreeSet<u64>`; `apply` takes the session's filed list to decide. A removal drops that sub-issue's edit. `edit_issue` on a filed id sets title and `summary` as the new body; `note` is refused as meaningless there. Session state marks each filed entry `edited` or `removed`, and `readOnly` is true unless the state is `waiting`.
- **Filing runs on its own thread.** `file` sets `busy` with activity "Filing", spawns the thread via `driver.explored`, and returns. Triage is a bot run per issue; the person watches the chat. The thread clears `busy` when it ends.
- **Order and stop.** Create and attach each draft, removing it from Next as soon as it is attached, so a retry never duplicates. Then `parent::render`, then pending changes (`edit_title`, `edit_body`, `drive::close`), then `triage::triage` for each new and edited number in that order. Closed (removed) issues are not triaged. The first error stops filing and is reported in the chat; what is done stays done.
- **Re-check at File.** Each pending change re-reads the sub-issue and its events with `parent::state`; if no longer `waiting` it is reported and dropped from pending. `drive::close` and `triage::triage` also refuse a live change, which is the backstop.
- **Edits make triage stale.** Writing the title and body changes `triage::basis`, so the sub-issue is re-triaged; nothing else marks it.
- **Telling the explorer.** The thread pushes a `factory` message into the chat and appends a note (filed numbers, applied and unapplied changes, any failure) that `answered` prefixes to the next prompt, as refusals are.
- **No prompting to explore again** is by omission: nothing in fx suggests it. "All merged · close it" is `parent::status`, which already exists; only a test is added.

## Risks

- A second File press during filing: refused by `busy`.
- Triage can cost money per issue; accepted, as `fx triage` does.
- The session closing during filing: `close` waits as today for the thread; the filing thread finishes first.
