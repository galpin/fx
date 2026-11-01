## Why

In the Workspace Spec tab the document list and the document body scroll together, while the Changes tab scrolls its list and diff on their own. `Spec` does not bound its height (no `min-h-0` on the nav or body, wrapping row), so the whole tab panel scrolls.

## What Changes

- `Spec` takes the Changes tab's layout: a `@container` wrapper, a column that becomes a row at `@xl`, and `min-h-0 overflow-auto` on both the document list and the body.
- Spec requirement for the Spec tab's independent scrolling, matching the Changes tab's.

## Impact

- `ui/src/components/Spec.tsx` only (class names); a test in `ui/src/components/Workspace.test.tsx` is not needed beyond the existing ones, as jsdom has no layout.
