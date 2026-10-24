## Context

See proposal.md. The change's proposal name is in the fold (`Change.proposal`); the files live in the worktree, which only the server can read.

## Goals / Non-Goals

**Goals:** the tab is read-only, shows the real files, and makes one request per open.

**Non-Goals:** validation, editing, history.

## Decisions

- **One route returns every file** rather than a listing and a file route. A change's OpenSpec folder is a few small Markdown files, so the page gets them all in one round trip and switches documents without another.
- **Rendered with the page's Markdown component**, which already sanitises. Task checkboxes come from GitHub-flavoured task lists, which `marked` renders as disabled checkboxes; the page styles them.
- **Task progress** is counted by the page from `- [x]` and `- [ ]` lines, the same lines the builder ticks.
- **The page refetches on events**, since the builder edits `tasks.md` as it works and each attempt end is an event.

## Risks / Trade-offs

- [A big design document] → still a few kilobytes; fine.
