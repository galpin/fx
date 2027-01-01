## Context

The `fx` layout is one tree shared by every space. The `fx-stack` mod's always-shown `sync` block rewrites it when what it shows changes (`Stack.sync()`), and also sends any agent tab back to the first tab, since agents are shown on the right. The `fx-top` block is the window's title bar and the only tab bar. Herdr has no labels on spaces, but mods share state through `shared()`/`setShared()`, which herdr keeps in `shared.json`; the sidebar already keeps `space.colors` there by space id.

## Goals / Non-Goals

**Goals:** mark one space as plain and have it behave as an ordinary Herdr space under the `fx` layout; switching back to an fx space restores fx's view.

**Non-Goals:** changing costs or issues in fx spaces; marking a space from the CLI or `fx.sh`; a key for the switch; changing where `fx:go` opens agents.

## Decisions

- **Where the mark lives:** `shared("fxPlain")`, a map from space id to `true`. It survives restarts like `space.colors`, needs no file of fx's own, and a space that is closed just leaves a stale id. Alternative: a naming convention on the space (rejected: renames would flip it, and it shows in the sidebar).
- **How a person marks it:** a button at the right of the title bar with herdr's `panel-right` icon, styled like the sidebar button: bright when the panel is shown, dim when hidden, with a tooltip ("Hide the fx panel in this space" / "Show …"). The icon says what happens, hiding the right-hand panel, where an "fx" text chip didn't. The title bar is shown in every space, so the switch is always reachable. Alternative: a sidebar menu item (rejected: the sidebar is herdr's `sheet-side` mod, not fx's).
- **One check, `isPlain(space)`**, used where fx takes over: `sync()` gets an empty list and a plain flag, which hides `fx-right`, shows `fx-left` and clears zoom, and is part of `sync()`'s key so switching spaces rewrites the layout; the render-time tab redirect and the `tabnext`/`tabprev`/`zoom` commands skip fx's handling (`tab.next`/`tab.prev` instead); `refreshCost()` and `refreshIssues()` return early; `mission()` lists every tab as a chip and leaves out the title and zoom button.
- **The person's tabs** show as chips just after the Mission Control title, not at the far right of the title bar where they were easy to miss. In a plain space every tab gets a chip after the space's name. A separate tab bar above Mission Control was tried and dropped: it showed only while the space had such tabs, and it took a row from the terminal.
- **Agents in a plain space** are left as ordinary tabs. `fx:go` still opens them in `fx.herdrSpace`; if that space is plain, the person sees them as tabs until they turn fx back on.

## Risks / Trade-offs

- Each switch between a plain and an fx space rewrites the layout file, as switching between spaces with different agents already does. → Same cost as today.
- Stale ids in `fxPlain` after a space is closed. → A few bytes; not worth pruning.
