## 1. Server

- [x] 1.1 `src/shell.rs`: add `PROJECT` as key `0` and say "the project shell" in the two errors that name a number. Unit test: opening `PROJECT` and run 1 in the same directory gives two shells, and `close_all` ends both. Verify with `cargo test shell`.
- [x] 1.2 `src/api.rs`: `POST /api/shell`, `/api/shell/input` and `/api/shell/resize` on `ctx.project.root`, returning `shown(root)`. `src/ui.rs`: `stream()` attaches `PROJECT` for `/api/shell`. Verify with `cargo build`.
- [x] 1.3 `tests/ui.rs`: input is refused before open, `pwd` prints the sandbox repo, a second open and stream replay `echo fx-42`, closing the stream leaves `sleep 308 &` running, `exit 7` gives `exited` and a refusal, and stopping `fx ui` ends a `sleep 309 &`. Verify with `cargo test --test ui`.

## 2. Terminal component

- [x] 2.1 `Terminal.tsx`: take `route`, plus optional `onOutput` and `active`, and swallow the toggle chord with `attachCustomKeyEventHandler`. `Workspace.tsx` passes `runs/${number}/shell`. Verify with `just ui-test` and `npx tsc --noEmit` in `ui/`.
- [x] 2.2 `lib/keys.ts`: chord bindings on the capture phase from any target; a test in `ui/src/lib/` that the chord fires with Ctrl held and from a textarea, and a plain key still does not fire there. Verify with `just ui-test`.

## 3. Drawer

- [x] 3.1 `Header.tsx`: the Terminal toggle with the dot, left of the theme toggle. `App.tsx`: `shellOpen`, `shellUnseen`, the chord binding, and the drawer mounted on first open and hidden when closed. Verify in `just ui-dev` on Issues, Agents and an open workspace: the view does not move, closing keeps a running `sleep`, output while closed shows the dot, opening clears it, and `exit` offers New shell.
- [x] 3.2 `docs/design/README.md`: the chord in Keymap, the toggle and the drawer in Layout reference. Add a story for the toggle with and without the dot. Verify with `just design-check` and `just ui-gallery`.

## 4. Checks

- [x] 4.1 `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-project-shell --strict` pass.
