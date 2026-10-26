## Why

`fx issues` and `fx ui` sort open issues by standing (needs you, in flight, queued, rest), then by number ascending. The newest issue is last in its group, but jumps to the top when it gains a needs-you mark or starts running. So it is sometimes first and sometimes last (#96). The reporter wants open issues by number, newest first.

## What Changes

- `fx issues` and the page's issues API list open issues by number descending, whatever their standing. The standing stays on each row, as the status text in the CLI and as `standing` in the API.
- Both read one shared ordering, so they cannot drift again.
- The page's queue keeps the order issues will start in, lowest number first, so "next to start" stays true.
- `fx issues --closed` and `fx triage --all` are unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli`: `fx issues` lists open issues newest first.
- `ui`: the Backlog lists issues newest first; the queue keeps start order.

## Impact

- `src/issues.rs`, `src/api.rs`: one shared open-issue ordering replaces the two sorts.
- `ui/src/lib/issues.ts`, `ui/src/App.tsx`: the queue is sorted ascending.
- `README.md`: the `fx issues` section no longer says "needs you first".
