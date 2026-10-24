# OpenSpec plan (proposed)

Order is by dependency. Each change should be small enough to review in one sitting. The gap analysis may merge, split or reorder these.

| # | Change | Scope |
|---|---|---|
| 1 | `add-ui-server` | `fx ui`: localhost server, embedded placeholder page, browser launch, session token, Ctrl+C shutdown. |
| 2 | `add-ui-frontend-shell` | Vite/React/Tailwind/shadcn app embedded in the binary; tokens; fonts; theme switching; header; Issues/Agents views as empty shells; the scene transition; keymap 1/2. |
| 3 | `add-design-language-check` | `docs/design/`, the Claude Code skill, the check script, CI hook. (May land before or with change 2.) |
| 4 | `add-ui-event-stream` | SSE endpoint and front-end store; event types mapped from the CLI's run lifecycle; dev fixture. |
| 5 | `add-issues-view` | Backlog, reader with Markdown and comments, queue/unqueue, J/K/Q. |
| 6 | `add-issue-editing` | Inline title and description editing, comment composer, write-back. |
| 7 | `add-run-queue-panel` | Shared Running/Queue panel, agent limit, auto-start, reorder. |
| 8 | `add-agents-floor` | Canvas floor with lanes from real stages, swarms, needs-you depth and pulse, accessible list, view toggle, queue card fly-in. |
| 9 | `add-agent-panel` | Panel preview, issue link, panel ⇄ workspace morph and dismiss. |
| 10 | `add-workspace-spec-tab` | OpenSpec viewer for the run's change folder. |
| 11 | `add-workspace-changes-tab` | Worktree diff, file list, follow agent, change summary, approve and merge. |
| 12 | `add-workspace-terminal` | Read-only transcript first; interactive PTY over WebSocket and pause as a follow-up if needed. |
| 13 | `add-activity-pane` | Activity list, unseen badge, docking and overlay. |
| 14 | `add-inbox-zero-cat` | The easter egg. Last and optional. |

## Proposal conventions

Every `proposal.md` includes, in addition to Why / What Changes / Impact:

- **Design references** — the `docs/design/` sections and inventory IDs this change covers.
- **Fidelity** — what matches the prototype exactly, what is adapted and why, and which prototype states to compare against.
- **Simplicity** — what was deliberately left out.

Requirements describe behaviour, not prototype values (e.g. "The Agents view SHALL show one lane per configured pipeline stage, in order").

Every `tasks.md` ends with:

- [ ] Run the design-language check on changed files and fix every error
- [ ] Compare against the prototype states listed under Fidelity, in Latte and Mocha
- [ ] Verify reduced motion and keyboard access
