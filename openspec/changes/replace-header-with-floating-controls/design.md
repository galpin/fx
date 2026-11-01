## Context

Mockups: https://claude.ai/artifact/BUm4qFh6jWyyX2ZGjUybo6 (screens 1 to 6). Today `App` is a column: `Header`, an error row, then the stage holding both views, with Activity docked to its right as a column that changes the stage's width.

## Decisions

- **One stage, everything floats.** `App` becomes a single full-height stage. The groups are absolutely placed at 16px from the top and sides, above the views (z-30). Views pad their content to start at 64px. The error row becomes a line under the command field.
- **The right-hand column starts at 56px** (the groups' 48px plus an 8px gap) and ends 16px from the bottom. The agent panel, the workspace it morphs into, and Activity all use it, so the workspace's morph from the panel keeps working. The workspace is not dimmed, so the switch and tools stay usable over it.
- **Dim rule in one place.** A `Scrim` (`fixed inset-0 bg-background/60`) sits under the command bar and the Terminal modal, above the groups (z-40, the layer at z-50). The Close and Explore confirmations already use the same fill at z-50 and stay as they are.
- **Activity floats** as a 340px card in the right-hand column, sliding in from the right with the spatial step and out the same way. It no longer narrows the stage. Opening Activity closes the agent panel, and focusing a change closes Activity.
- **Command bar keeps the add bar's logic.** `AddBar` is restyled and renamed `CommandBar`; adding, the Explore row and the added list don't change. Its closed state is a button in the centre group; open, the same position holds the 560px card. Its first row reads "Add ‘…’" with ↵ once there is text.
- **`⌘K`.** `handleKey` stops swallowing `⌘K` and passes it to a `Meta+k` binding. Other `⌘` chords still do nothing.
- **Project popover data.** `GET /api/project` returns `{ repo, branch, path }`: `git branch --show-current` in the project root, and the root with the home directory shown as `~`. It runs only when the popover opens, so the 60s refresh adds no git calls.
- **Scale through the existing components.** Change sizes where they are set (the button sizes in `components/ui/button.tsx`, the classes in each component) and keep the 4px grid. No new tokens: the groups use `--card`, `--input`, `--muted` and `--shadow-sm`.
- **Narrow windows.** Below 900px, the field shows only its **+** icon at 32px; open, the card is the window width less the gutters.
- **Dark mode.** The groups keep the `--input` border, which carries the edge where Mocha's small shadow disappears.

## Risks

- The views now run under the groups. Anything at the very top of a view (the backlog header, the reader's title, the floor's Running card) must start at 64px or it hides behind them; the stories and a check at both widths cover this.
