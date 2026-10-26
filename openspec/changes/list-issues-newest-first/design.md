## Decisions

- Add one `newest_first` ordering in `src/issues.rs` (sort by number descending) and use it in `open_rows`, `closed_rows`, `untriaged` and the API `list`, so the lists cannot drift apart again.
- The UI needs no change: `ui/src/components/Issues.tsx` filters the API order into backlog and queue, so both keep newest first.
- Keep `standing` on rows and API output; only the sort key drops it.
- `triage_all` only removes duplicates and keeps the given order, so it needs no change.
