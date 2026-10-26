## Decision

Replace `flex-wrap` on the row in `Changes` with a layout that gives the row a definite height: the row fills the tab (`min-h-0 flex-1`) and each pane has `min-h-0` and `overflow-auto`. Keep the narrow-width stacking by switching direction at a width breakpoint (column below, row above) instead of wrapping, so the list and the diff each take a bounded share of the height when stacked. The tab panel in `Workspace.tsx` is left alone because Spec and Terminal rely on it.

Rejected: removing `overflow-auto` from the tab panel, which would break the Spec tab's scrolling.

## Risks

The wrap used flex-basis (220px and 380px) to decide when to stack. A fixed breakpoint approximates it, so check both widths in the story.
