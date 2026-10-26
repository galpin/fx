## Context

`issues::open_rows` (src/issues.rs) and `list` in src/api.rs each sort by `(standing, number)`. The page keeps the API order and splits it into backlog and queue with `inBacklog` and `inQueue`. The reader shows a queued issue's position as its index in the queue list, and "next to start" is index 0. The driver starts queued issues in number order.

## Decisions

- **Sort by number descending alone.** The reporter chose newest first over grouping by state, and the symptom is the newest issue moving. Standing stays as a field and a status, not a sort key.
- **One ordering.** Add `issues::open(ctx)`, which returns the open issues sorted by number descending. `open_rows` and the API's `list` both call it and keep that order, with no sort of their own. A test on it pins the order.
- **The queue stays ascending.** A single descending API order would make the queue run backwards, and "next to start" would name the last issue to start. The page sorts the queue by number ascending in one helper in `ui/src/lib/issues.ts`, used by `App.tsx`. The API order is not changed for this.
- **Out of scope.** `untriaged` (triage order, ascending), `closed_rows` and `fx triage --all` are separate orders.
