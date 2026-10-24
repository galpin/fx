## 1. Highlighter

- [x] 1.1 Add `highlight.js` at an exact version to `ui/package.json` and the lock. `ui/src/lib/highlight.ts`: extension to language, hunk side to per-line HTML (split at newlines, spans closed and reopened), cache keyed by language and text. `highlight.test.ts` covers a recognised file, an unknown extension returning plain, a multi-line comment, escaped markup in source, and a cache hit. `just ui-test` passes.

## 2. Page

- [x] 2.1 `Changes.tsx`: build old and new sides per hunk, highlight each, and render each line's code from its side's HTML; unknown language renders the current text. `app.css`: map `hljs-*` classes to `--cat-*` and `--muted-foreground`, never red.
- [x] 2.2 `Panels.stories.tsx`: the Changes story adds a TypeScript file with a multi-line comment and a file with an unrecognised extension.

## 3. Checks

- [x] 3.1 `just ui`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate highlight-changes-diff --strict` pass.
- [x] 3.2 `just design-check`; fix every error.
- [x] 3.3 In `just ui-gallery`, check the Changes story in Latte and Mocha: colours legible on add, delete and plain rows; the unrecognised file stays plain.
