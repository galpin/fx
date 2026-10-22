## Why

`fx ui` serves a placeholder. The real page needs its skeleton before any feature can land on it: the toolchain, the tokens, the theme, the header and the two views.

## What Changes

- A front end under `ui/`: Vite, React, TypeScript, Tailwind v4 and shadcn, built to `ui/dist/`, which we commit so `cargo build` and `cargo install` need only Rust. The page is still served from the binary, nothing else.
- The design tokens from `ui/src/styles/tokens.css`, bundled fonts (Instrument Sans, JetBrains Mono), and a theme that follows the system by default and can be toggled between Latte and Mocha, remembered in the browser.
- The header: repository name, the Issues/Agents segmented switch, the theme toggle.
- The Issues and Agents views as empty shells, and the scene transition between them: 480ms, symmetric, no movement under reduced motion.
- Keys `1` and `2` switch views; `Esc` closes the top layer (nothing yet). Shortcuts never fire while typing.
- `GET /api/project` returns the repository name for the header.
- `just ui` builds the page, `just ui-dev` runs Vite against a running `fx ui`, and `just check` builds the page and runs the design-language check over it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the page's shell: theme, header, views, scene transition, keymap, and `/api/project`.

## Impact

- `ui/`: the app, its config and its committed build.
- `src/ui.rs`: the `/api/project` route and a JSON reply helper.
- `justfile`: `ui`, `ui-install`, `ui-dev`; `check` runs the build and the design check.
- AGENTS.md: the page's commands.

## Design references

`docs/design/README.md`: Tokens, Type, Shape and space, Motion (Scene), Keymap, Layout reference (Header). Inventory: S1 (without the activity toggle, which lands with `add-ui-events`), S2, S3 (`1`, `2`, `Esc`), S4.

## Fidelity

Matches the prototype exactly: the header's geometry (36px controls, radius 8 and 6, the segmented switch's muted track, selected tab on card with `--shadow-sm`) and the theme toggle's icons. The two layers' transforms in the scene transition (Issues rotates down and away, Agents comes forward from depth). Adapted: the transition is a CSS transition on the layers, not a frame loop; the reverse is exact because the easing is symmetric. The repository name comes from `origin`. Compare against: the header in Issues and in Agents, mid-transition, Latte and Mocha.

## Simplicity

Left out: the activity toggle and the needs-you badge (later changes), any content in either view, a router (the view is state), a state library.
