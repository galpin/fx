## Why

The top bar takes a full row for the repo name, the view switch and five buttons. The add bar, the agent panel and dialogs open underneath it and compete with it, and most of the UI is a size larger than it needs to be (#143).

## What Changes

- **BREAKING (UI):** the `Header` component goes. Its controls float over the view: the mark and the Issues/Agents switch at the top left. The tools (Terminal, Activity, theme) move into the project menu on the mark, which carries a dot for new activity or shell output, so nothing else sits along the top and the right-hand column and the reader start 16px from the top.
- The repo name leaves the screen. Clicking the mark opens a project popover with the repo, the branch and the checkout's path, and Open on GitHub. A new `GET /api/project` gives the branch and path, read only when the popover opens.
- The add bar becomes the command bar: a 560px card at the top centre, opened with `⌘K` or `N`, with nothing on the page while it's closed. Its first row adds the text as an idea (Enter); the Explore row and the list of added issues stay as they are. `N` and `⌘K` open it. The **+** button goes.
- A layer in the centre darkens the whole page with the `--scrim` token, Crust at 40% in Latte and 70% in Mocha: the command bar, confirmations (already) and the Terminal modal. Layers in the right-hand column don't: the agent panel, the workspace and Activity.
- Explore, the workspace and the Terminal become one centred dialog over a darkened page, up to 1280 × 860. The workspace still grows out of the agent panel, into the dialog.
- Activity stops being docked and becomes a floating card in the right-hand column, like the agent panel. Opening one closes the other.
- The UI goes one step denser: page gutter 16, content from 64px, issue title 20, panel titles 16, section headings 13 semibold, headings in an issue body 14, groups 32px with 26px buttons, text buttons 32, backlog rows 32, reader side padding 24, cards 16/20 padding with a 12 gap, panel and workspace headers 40 with tab rows 36.
- `docs/design/README.md` (Type, Shape and space, Keymap, the layout reference and the dim rule), the Ladle stories and the changelog follow.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ui`: the header requirements become the floating groups and the project popover; the add bar becomes the command bar; the Terminal modal dims the page; Activity floats in the right-hand column.

## Impact

- `ui/src/App.tsx`, `ui/src/components/{Header,AddBar,Activity,Agents,Running,Issues,Parent,AgentPanel,Workspace,Explore,Markdown}.tsx`, `ui/src/components/ui/button.tsx`, `ui/src/lib/keys.ts`, `ui/src/styles/*`, `ui/src/stories/*`.
- `src/api.rs` (`GET /api/project`), `tests/ui.rs`.
- `docs/design/README.md`, `.claude/skills/design-language/` if its check knows the old sizes, `README.md` where it mentions the header or `⌘K`, `CHANGELOG.md`.
- Out of scope: commands and matching issues in the command bar (the placeholder stays "Add an idea" until there are commands), and Explore from the command bar beyond today's row.
