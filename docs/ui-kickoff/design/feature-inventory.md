# Feature inventory

Every feature of the prototype, tagged:

- **Design** — must match the prototype (layout, tokens, motion, copy).
- **Pattern** — keep the behaviour, adapt to real data from the CLI.
- **Simulated** — the prototype fakes it; replace with real data or drop.
- **Out of scope** — explored and removed; do not build.

The gap analysis fills in **Source in code** for every Design and Pattern row.

## Shell

| ID | Feature | Tag | Notes / open questions | Source in code |
|---|---|---|---|---|
| S1 | Header: repo name, Issues/Agents switch, theme toggle, activity toggle | Design | Repo name = the space? | |
| S2 | Issues ⇄ Agents transition (scene, 480ms, symmetric) | Design | | |
| S3 | Keymap: 1, 2, J, K, Q, A, E, Esc | Design | | |
| S4 | Theme: system default, Latte/Mocha toggle | Design | Persist choice in localStorage | |
| S5 | Needs-you badge on the Agents tab | Pattern | Count of runs in a needs-you state | |
| S6 | Activity pane: event list, unseen count, docks/overlays | Pattern | Fed by the event stream | |

## Issues

| ID | Feature | Tag | Notes / open questions | Source in code |
|---|---|---|---|---|
| I1 | Backlog list: number, title, labels, author, age, comment count | Pattern | Where do issues come from? GitHub via API, `gh`, or local files? | |
| I2 | Reader: title, labels, Markdown description, comments | Pattern | Real Markdown rendering (prototype is simplified) | |
| I3 | Queue / Remove from queue | Pattern | Does the CLI already have a queue? | |
| I4 | Inline edit of title and description | Pattern | Writes back to the issue source | |
| I5 | Comment composer | Pattern | Writes back to the issue source | |
| I6 | Running / Merged state in the reader with "Open in Agents" | Design | | |

## Running and Queue panel (shared by both views)

| ID | Feature | Tag | Notes / open questions | Source in code |
|---|---|---|---|---|
| Q1 | Running rows: dot, number, title, stage bar, state; needs-you first | Pattern | | |
| Q2 | Agent limit stepper ("4 of 4", "4 · limit 2") | Pattern | Maps to the CLI's concurrency setting? | |
| Q3 | Next queued issue starts automatically when a slot frees | Pattern | Does the CLI schedule, or should the UI ask it to? | |
| Q4 | Queue list with up/down reorder; collapsed on Agents, open on Issues | Pattern | | |

## Agents view (the floor)

| ID | Feature | Tag | Notes / open questions | Source in code |
|---|---|---|---|---|
| A1 | 3D floor, one lane per pipeline stage, left to right | Pattern | Lanes from the CLI's real stages, not Plan/Code/Test/Review | |
| A2 | Uniform swarms, progress trails, depth = needs you, slow pulse | Design | Progress within a stage: real or indeterminate? | |
| A3 | Label rule: titles up to 5 agents, numbers above | Design | | |
| A4 | Angled / Overhead view toggle (icons) | Design | | |
| A5 | Next queued card on the floor; flies in and becomes a swarm | Design | | |
| A6 | Accessible agent list (the panel) as the source of truth | Design | | |
| A7 | Which run states count as "needs you" | Pattern | Map CLI states to Has a question / Ready for review | |

## Agent panel and workspace

| ID | Feature | Tag | Notes / open questions | Source in code |
|---|---|---|---|---|
| W1 | Panel: issue link, title, status, stages, latest agent message | Pattern | Is there a "latest message" in the run's output? | |
| W2 | Panel ⇄ workspace morph, dismiss, shared header geometry | Design | | |
| W3 | Spec tab: OpenSpec change viewer (proposal, spec deltas, design, tasks) | Pattern | Where is each run's change folder? Tasks progress from `tasks.md` checkboxes | |
| W4 | Changes tab: file list, unified diff, follow agent | Pattern | `git diff` of the run's worktree; refresh on events | |
| W5 | Terminal tab: interactive shell in the worktree, pause agent | Pattern | Needs a PTY over WebSocket; can v1 be read-only? Can a run be paused? | |
| W6 | Approve and merge | Pattern | What does merge mean here: local merge, PR, `gh pr merge`? | |
| W7 | Change summary in header (files, +, −) | Pattern | From the diff | |
| W8 | Issue number links back to the issue | Design | | |

## Simulated in the prototype (replace or drop)

Plan/Code/Test/Review stages · progress values · triage verdicts · sample issues, comments and authors · generated diffs · generated OpenSpec documents · the fake shell and its outputs · agent questions and code references · seeded merges · the swarm simulation itself (drive it from real events).

## Out of scope (do not build)

Answering agent questions · chat/conversation with agents · request changes · command palette · peek · backlog filters · ask for detail · not now / set aside · start now · triage strip · signal colour options (Peach is fixed) · "lively" motion · night sky.

## Last, and optional

| ID | Feature | Tag |
|---|---|---|
| E1 | Inbox-zero rainbow cat, `zzz` / triple-click, petting | Design |
