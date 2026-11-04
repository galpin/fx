## Why

In the Issues view, scrolling a long issue detail scrolls the Running and queue sidebar out of view with it. The backlog sidebar is pinned to the visible height and stays put; the Running sidebar is not, so the two sides behave differently (#196).

## What Changes

- At the widths where the Running sidebar sits beside the issue, it is pinned to the top of the Issues view at the view's height, as the backlog already is, and scrolls within itself when its content is taller.
- Below that width the sidebar wraps under the detail as it does now.

## Impact

- `ui/src/App.tsx`: the `<aside aria-label="Running and queue">` classes.
- `ui/dist` is rebuilt.
