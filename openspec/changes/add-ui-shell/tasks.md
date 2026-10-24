## 1. Toolchain

- [x] 1.1 Create `ui/` with Vite, React, TypeScript, Tailwind v4 (`@tailwindcss/vite`), shadcn (`button`), `lucide-react` and the two `@fontsource` families, pinned in `package.json`; `npm ci --prefix ui` succeeds.
- [x] 1.2 Configure Vite for fixed output names under `ui/dist/assets/` and a dev proxy from `/api` to `http://127.0.0.1:7777`; `npm run build --prefix ui` writes `ui/dist/index.html` and `ui/dist/assets/`.
- [x] 1.3 `ui/src/styles/index.css` imports Tailwind, the fonts and `tokens.css`, and exposes the tokens with `@theme inline`; the design check passes on it.

## 2. The shell

- [x] 2.1 `src/ui.rs`: `GET /api/project` returns `{ "repo" }` as JSON; the server test checks it.
- [x] 2.2 The page reads the token from `?t=` and sends it as `X-Fx-Token` from one `api()` helper; the header shows the repository name from `/api/project`.
- [x] 2.3 Theme: system by default, toggle between Latte and Mocha, remembered in `localStorage`; the `dark` class and `color-scheme` on `<html>`.
- [x] 2.4 Header with the segmented Issues/Agents switch and the theme toggle, to the prototype's geometry.
- [x] 2.5 Two layers with the scene transition; keys `1`, `2`, `Esc` through one keymap hook that ignores fields and modifiers.

## 3. Build, docs, checks

- [x] 3.1 justfile: `ui-install`, `ui`, `ui-dev`; `build` and `release` depend on `ui`; `check` runs `ui`, fails on a stale `ui/dist`, and runs `design-check --all`. AGENTS.md lists them.
- [x] 3.2 Commit `ui/dist`; `cargo build` and `cargo test` pass.
- [x] 3.3 Run the design-language check on changed files and fix every error.
- [x] 3.4 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 3.5 Verify reduced motion and keyboard access.
