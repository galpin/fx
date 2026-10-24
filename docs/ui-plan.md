# `fx ui`: the changes, in order

The web UI for `fx`, built from the prototype under `docs/design/prototype/` one OpenSpec change at a time. The `Inventory:` IDs in the proposals (A1, W5, …) refer to the kickoff's feature inventory, which is no longer in the tree; it is in git history before commit 34d1e57. Each change is one proposal with its own tests; order is by dependency.

Every proposal carries, besides Why, What Changes and Impact: **Design references** (the `docs/design/README.md` sections and inventory IDs it covers), **Fidelity** (what matches the prototype exactly, what is adapted and why, and which prototype states to compare against) and **Simplicity** (what was left out). Every `tasks.md` ends with the design-language check, the Latte/Mocha comparison, and the reduced-motion and keyboard check.

| # | Change | Scope |
| --- | --- | --- |
| 1 | `add-ui-server` | `fx ui`: a `tiny_http` server on `127.0.0.1` and a free port, a session token every request must carry, a placeholder page embedded with `rust-embed`, the browser opened with the `open` crate, `--port` and `--no-open`, and the existing Ctrl-C handling. The page is compiled in, so `fx` stays one binary. |
| 2 | `add-ui-shell` | The page: Vite, React, TypeScript, Tailwind v4 and shadcn under `ui/`, built to `ui/dist/` by `build.rs` during `cargo build`, not committed. Tokens, bundled fonts, the system/Latte/Mocha theme, the header with the Issues/Agents switch, the two views as empty shells, the scene transition, keys `1`, `2` and `Esc`. `just ui`, `just ui-dev`, and `just check` builds and design-checks the page. |
| 3 | `add-ui-issues` | `GET /api/issues` (the open issues with author, age, comment count, standing and a live-change summary), the backlog list, the reader with sanitised Markdown and comments, Queue and Remove from queue (`fx: queued` through `gh`), keys `J`, `K`, `Q`, and the Running/Merged state in the reader. |
| 4 | `add-ui-events` | `GET /api/events`: Server-Sent Events tailing `events.jsonl`, plus `issues.changed` after the server's own GitHub writes. The page's store refetches on each. The activity pane with its unseen count, docked or overlaid, key `A`. |
| 5 | `add-ui-running` | `GET /api/runs` (every live change folded), the shared Running/Queue panel, the needs-you badge, the `limit` setting and `POST /api/limit`, and the server as a driver: it starts the next queued issue when a slot frees and resumes a stopped change, holding each change's lock like `fx go`. Stops record their labels and return without prompting. |
| 6 | `add-ui-floor` | The canvas floor: one lane per stage derived from the change's next step, swarms, progress trails, needs-you depth and pulse, the label rule, the angled/overhead toggle, the queue card fly-in on `Started`, and the accessible list as the source of truth. |
| 7 | `add-ui-agent-panel` | The agent panel, the morph between panel and workspace and dismiss, key `E`, and `POST /api/runs/:n/decide`: approve, revise, drop, go on, answer, merge and edit message, each shown only at its stop. |
| 8 | `add-ui-workspace-spec` | The Spec tab: the run's OpenSpec change folder read from its worktree, tasks progress from `tasks.md`. |
| 9 | `add-ui-workspace-changes` | The Changes tab: `git diff` and `--numstat` against the merge base, file list following the last written file, change summary in the header, refreshed while an attempt is open. |
| 10 | `add-ui-workspace-terminal` | The Terminal tab: a shell prompt in the change's worktree; each command runs to completion and prints its output. Superseded by 13. |
| 11 | `add-ui-issue-editing` | Inline edit of title and description (`gh issue edit`), the comment composer. |
| 12 | `add-ui-inbox-zero-cat` | The easter egg. Last and optional. |
| 13 | `add-ui-worktree-shell` | The Terminal tab as a real shell: xterm.js on the page, a pseudo-terminal on the server, output over SSE, input and resize over POST, as meks does. |

All thirteen changes have landed on `feature/ui`. Left for later: queue reorder (issue-number order until a long queue needs it), pause (bots have no per-change cancel), request changes, chat with agents, and everything the inventory marks out of scope.
