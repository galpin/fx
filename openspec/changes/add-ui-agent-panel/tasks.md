## 1. Server

- [x] 1.1 `src/drive.rs`: `Decision` and `decide`, sharing the recording and relabelling with the prompt branches through `Steps` methods; `Steps::land` reachable; the route test covers a decision at the wrong stop.
- [x] 1.2 `src/ui.rs`: `respond` reads `POST` bodies; add `Driver::run`. `src/api.rs`: `POST /api/runs/:n/decide` parsing the body and refusing unknown actions.
- [x] 1.3 `tests/ui.rs`: approve through the route on the scripted change records the approval and the server builds on; `merge` at the approval stop is refused.

## 2. Page

- [x] 2.1 `AgentPanel.tsx`: header row, title, status, stage bar, latest message, the stop's actions with inline fields; close by button, `Esc` and empty floor.
- [x] 2.2 `Workspace.tsx`: header with the shared geometry, the tab strip with empty panels; the morph and dismiss through `clip-path` over the spatial step; `E`.
- [x] 2.3 `App.tsx`: selection opens the panel on Agents; Open in Agents from the reader; keys `e` and `Escape`.

## 3. Checks

- [x] 3.1 `just ui`, commit `ui/dist`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-agent-panel --strict` pass.
- [x] 3.2 Run the design-language check on changed files and fix every error.
- [x] 3.3 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 3.4 Verify reduced motion and keyboard access.
