## Why

The Explore chat keeps a breakdown, but nothing files it: the File and triage button is disabled, and `check` in `src/explore.rs` refuses every filed sub-issue. A person needs to turn drafts into triaged sub-issues, and to reopen Explore on a parent later with clear rules for what may still change.

## What Changes

- `POST /api/issues/{n}/explore/file` files the Next drafts as sub-issues in order, writes the outline and Later lines to the parent's body, applies pending edits and removals of filed sub-issues, triages each new or edited issue, then clears the drafts. It is refused while the explorer is replying (409), and runs on its own thread while the session shows it as busy.
- The explorer may act on a filed sub-issue only while it is waiting (open, no live change, not queued). Edits and removals are held as pending in the session. Queued, running, merged and closed sub-issues are refused with a reason.
- At File time each pending change is checked again; one whose sub-issue has since been queued or started is reported and left unapplied.
- A failed step stops filing and says so in the chat; issues already created stay filed and leave the drafts.
- The session's next prompt tells the explorer what was filed, with the new numbers.
- The page enables the button, posts to the endpoint, and marks pending items "edited" or struck through.

## Capabilities

### New Capabilities

### Modified Capabilities

- `explore`: rules per item state, pending changes, and the file endpoint.
- `ui`: the File and triage button and the pending marks.

## Impact

- `src/explore.rs` (pending state, per-state checks, filing, prompt note), `src/api.rs` (route), `src/triage.rs` and `src/drive.rs` called, not changed.
- `ui/src/components/Explore.tsx`, `Breakdown.tsx`, `ui/src/lib/explore.ts`, fixtures and stories.
- `CHANGELOG.md` line under Added.
- No change to `events.jsonl` or `costs.jsonl` shapes.
