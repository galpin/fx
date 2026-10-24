## Context

See proposal.md. The server embeds `ui/dist/` with `rust-embed`; `/assets/*` is served without a token, `/` and `/api/*` with it. The tokens file is already at `ui/src/styles/tokens.css` and the design check reads `ui/src`.

## Goals / Non-Goals

**Goals:** the smallest app the later changes can fill in, faithful to the prototype's header and scene transition, with every colour, size, radius and duration coming from the tokens.

**Non-Goals:** routing, a state library, server-side rendering, hot reload inside `fx ui` (Vite's dev server does that).

## Decisions

- **`ui/dist` is built, not committed.** `build.rs` runs `npm ci` when `ui/node_modules` is missing or older than `ui/package-lock.json` and `vite build` whenever the page's source is newer than the build, leaving type checks to `just check`, so the binary embeds a page built from the current source. Committing the build would rewrite a large minified file on every page change and conflict between branches. The cost is that building `fx` needs Node.js.
- **Tailwind v4 over hand-written CSS.** The tokens are exposed to utilities through `@theme inline`, as the tokens file already sketches, so `bg-card`, `text-muted-foreground`, `rounded-md` and the rest resolve to tokens and the design check sees no raw values. The few things utilities express badly (the scene transition, the segmented switch) are CSS classes beside the tokens.
- **shadcn components as copied source**, added by its CLI as each change needs one. This change adds `button`.
- **Scene transition as a CSS transition** on two absolutely positioned layers in a stage with perspective, the transforms taken from the prototype's `stepView`. `--dur-scene` and `--ease-spatial` drive it, and reduced motion sets the duration to zero through the tokens file, so nothing moves.
- **Theme** is a `dark` class on `<html>`, since the tokens file keys Mocha on `.dark`, plus `color-scheme`. The choice is kept in `localStorage` under `fx.theme`; absent, the system preference applies and is followed live.
- **Token in the page.** The page reads `?t=` once and sends it as `X-Fx-Token` on every API call. The URL keeps it, so a reload still works.
- **Keymap as one hook** on `window`, with a table of key to action that later changes extend. It ignores inputs, textareas, contenteditable and any modifier.
- **Dev loop.** `just ui-dev` runs Vite with `/api` proxied to `fx ui --no-open --port 7777`; the person opens Vite's address with the token `fx ui` printed.

## Risks / Trade-offs

- [A build machine without Node.js] → the build fails with a message naming npm; a prebuilt release would let users install without Node.js.
- [Vite's chunking produces extra files] → one entry, no manual chunks; fonts are the only other assets.
