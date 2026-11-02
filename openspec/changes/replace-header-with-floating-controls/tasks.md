## 1. Server

- [x] 1.1 Add `GET /api/project` returning `{ repo, branch, path }` in `src/api.rs`, with a test in `tests/ui.rs`.

## 2. Floating controls

- [x] 2.1 Replace `Header` with the mark and switch at the top left floating over a single full-height stage in `App`; move the error line to the top centre. Add the project menu on the mark, holding Terminal, Activity and the theme.
- [x] 2.2 Turn `AddBar` into `CommandBar`: the 560px card, the "Add ‘…’" row, `N` and `⌘K` (`handleKey` passes `Meta+k`), with nothing on the page while closed. Update the key tests.
- [x] 2.3 Add the `Scrim` under the command bar and the Terminal modal; place the Terminal modal below the groups.
- [x] 2.4 Float Activity in the right-hand column; move the agent panel and workspace into the same column; opening one closes the other. Centre Explore, the workspace and the Terminal in one `Dialog`.

## 3. Scale

- [x] 3.1 Apply the new scale across the Issues view (backlog, reader, Running/Queue, Parent), the Agents view (Running card, camera toggle), the agent panel, the workspace, Explore and the button sizes.

## 4. Docs and checks

- [x] 4.1 Update `docs/design/README.md` (Type, Shape and space, Keymap, Layout reference, the dim rule), replace the header stories in `ui/src/stories/`, update `README.md` where it mentions the header or `⌘K`, and add a Changed line ending `(#143)` to `CHANGELOG.md`.
- [x] 4.2 Run `just ui-test`, `just design-check`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` and `openspec validate replace-header-with-floating-controls --strict`, and check both views in light and dark at 1280 and 800px.
