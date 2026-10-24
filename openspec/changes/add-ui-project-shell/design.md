## Context

`Shells` in `src/shell.rs` keeps `HashMap<u64, Arc<Shell>>` keyed by run number, with a replay buffer, `prune` and `close_all`. The routes in `src/api.rs` and the stream in `src/ui.rs` already take a number. `Terminal.tsx` hardcodes `runs/${number}/shell` in three places. See `add-ui-worktree-shell/design.md` for why a session outlives its pane.

## Goals / Non-Goals

**Goals:** one project shell, reachable from every view, that survives closing the drawer.

**Non-Goals:** several shells, tabs, a resizable drawer, surviving a restart.

## Decisions

- **The project shell is key `0` in the same map.** GitHub numbers start at 1, so `0` cannot clash. `pub const PROJECT: u64 = 0` in `shell.rs`. `open`, `attach`, `write`, `resize`, `prune` and `close_all` then work unchanged, including the replay buffer, exit detection and hang-up on `fx ui` stop. A separate slot would repeat all of it. The two error messages that say `#{number}` say "the project shell" for `0`.
- **The working directory is `ctx.project.root`**, the git top level of the checkout `fx ui` was started in. It is not the data directory, which is `ctx.project.dir()`. `prune` ends a shell whose directory was replaced, which also covers the project root.
- **Routes.** `(Post, ["shell"])` calls `driver.shells.open(PROJECT, &ctx.project.root)` and returns `shown(root)`. `input` and `resize` call `write` and `resize` with `PROJECT`. In `stream()` the path `/api/shell` attaches `PROJECT`; the run path keeps parsing a number.
- **`Terminal` takes `route`** (`shell` or `runs/12/shell`) in place of `number`. `sender`, `connect` and the resize call build their URLs from it. The effect depends on `route`. The Terminal tab passes `runs/${number}/shell`.
- **Two optional props on `Terminal`.** `onOutput` is called on each `data` event. `active` is true while the pane is visible; becoming active focuses the terminal, since `connect` only focuses on first attach. The Terminal tab passes neither, so it behaves as before.
- **The drawer stays mounted once opened**, hidden with `hidden` when closed, as `Workspace` does for its Terminal tab. The stream stays open, so closing never detaches the page's pane and output keeps arriving. It is mounted on first open, so the shell starts then and not at page load. Output printed before the page first opens the drawer shows no dot.
- **The dot.** `App` holds `shellOpen` and `shellUnseen`. `onOutput` sets `shellUnseen` when `shellOpen` is false, read from a ref. Opening clears it. A replay on reconnect only resends bytes after `Last-Event-ID`, so it does not mark. The Header gets a `Terminal` icon button next to Activity: `aria-pressed`, `title="Terminal (Ctrl+`)"`, `aria-label` "Terminal, new output" when marked, and a small dot where Activity shows its count.
- **The drawer overlays the bottom of the stage.** It is absolutely positioned at the bottom of `.stage`, 40% high with a minimum of 12rem, above the agent panel's layer. The views are not resized or reflowed, which meets "does not displace the view". The cost is that it covers the lower part of the view while open. The Activity panel is outside `.stage` and is not covered.
- **Shortcut: `Ctrl` + `` ` ``.** A plain letter cannot work while xterm has focus, and `useKeys` skips events with a modifier and events from inputs, which includes xterm's textarea. `useKeys` gains chord keys: a binding named `Ctrl+\`` fires with the modifier held and from any target, on the capture phase so xterm cannot stop it. `Terminal` adds `attachCustomKeyEventHandler` returning false for that chord, so the chord is not sent to the shell. The chord is VS Code's, and works on macOS, where Ctrl is not Cmd.
- **`Esc` goes to the shell.** Inside xterm it already reaches the shell, because `useKeys` ignores the textarea. Outside it, `Esc` keeps closing the workspace or focus. It never closes the drawer, so vi users keep it.
- **Docs.** Keymap gains `Ctrl `` ` terminal drawer`. Layout reference gains the toggle in the Header and the drawer.

## Risks / Trade-offs

- [The drawer covers the bottom of the view] → chosen over shrinking the view so the floor canvas and the issue composer never reflow. Close it with the toggle or shortcut.
- [Key `0` is a convention] → issue numbers start at 1 on GitHub; the constant is named and the unit test opens it beside a run's shell.
- [Ctrl+` sends NUL in some terminals] → rarely used, and the chord is swallowed only for this key.
- [`fx ui` run from inside a factory worktree gives that worktree as the root] → the shell starts where `fx` was started, which is what the person ran it from.
