## Why

In the Changes tab, a long diff or many files scroll the whole tab, so the changed-files list moves out of view with the content (#100). The row holding the two panes is `flex-wrap`, so a wrapped line is as tall as its content and never gets a bounded height. The panes' own `overflow-auto` never applies, and the tab panel scrolls instead.

## What Changes

- The Changes tab bounds the height of the file list and the diff pane to the tab, so each scrolls on its own and the list stays in view while the diff scrolls.
- At a narrow width the panes still stack, and each still scrolls within the tab.
- The Ladle story for the Changes tab gets enough files and a long diff to show the bug and its fix.

## Capabilities

### Modified Capabilities

- `ui`: the Changes tab scrolls its file list and its diff independently.

## Impact

- `ui/src/components/Changes.tsx` layout classes only. Spec and Terminal tabs share the tab panel and stay untouched.
- `ui/src/stories/Panels.stories.tsx` and `ui/src/lib/fixtures.ts` for the story.
