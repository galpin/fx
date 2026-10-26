## 1. Reproduce

- [x] 1.1 Extend the `ChangesTab` story in `ui/src/stories/Panels.stories.tsx` (fixtures in `ui/src/lib/fixtures.ts`) with enough files to overflow the list and a diff long enough to overflow the pane, in a bounded-height tab-like wrapper

## 2. Fix

- [x] 2.1 In `ui/src/components/Changes.tsx`, replace the row's `flex-wrap` with a bounded layout (column below a breakpoint, row above), with `min-h-0` and `overflow-auto` on both panes
- [x] 2.2 Check the story at wide and narrow widths, then run the design-language skill and `just design-check`
