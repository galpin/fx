## Context

See proposal.md. `issues::standing` already decides where an issue stands for `fx issues`; `Gh::label` already sets and clears stage labels; `log::live` says whether a change is live. The server from `add-ui-server` passes `/api/*` requests through once the token checks out.

## Goals / Non-Goals

**Goals:** one read that feeds the whole view; writes that call exactly what the CLI calls; nothing cached.

**Non-Goals:** queue order, edits, a per-issue route (the list already carries bodies and comments, as `gh issue list` returns them).

## Decisions

- **Routes in `src/api.rs`**, returning `Result<Option<Value>>`: `None` is 404, `Err` becomes `{ "error": message }` with status 500 so the page can show the message. The server stays a thin dispatcher.
- **The issue JSON is the `gh` shape** (`serde(rename_all = "camelCase")` on `Issue`, `Comment`), plus `standing`, `phase`, `kind`, `live`, `driven`. The page builds its own lists (backlog, queue) from those flags, as docs/concepts.md asks: the server serves the domain, not the view.
- **Unqueue clears the stage label** rather than restoring `fx: ready`, because the server cannot know what the label was. The log still holds the verdict, so `fx issues` and the page still know the issue is triaged.
- **Markdown in the page** with `marked` and `dompurify`, not GitHub's renderer. That saves a network call per read, and GitHub's HTML would still need sanitising before `innerHTML`.
- **Refetch, not patch.** After a write the page refetches the list rather than editing its copy; a `gh` round trip is about a second, and the page then shows what GitHub holds.
- **Keys from one table** in `App`, extended from the shell's: the bindings close over the current backlog and selection.

## Risks / Trade-offs

- [`gh issue list` returns up to 200 issues with bodies and comments on every refetch] → the page refetches only on its own writes, focus and a minute's timer; `Gh::list` already caps at 200.
- [A label someone changes on GitHub shows only on the next refetch] → by design, as the CLI reads GitHub fresh each run; `add-ui-events` adds no GitHub events either.
