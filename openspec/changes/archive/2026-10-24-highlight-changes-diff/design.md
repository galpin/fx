## Context

`Changes.tsx` parses the diff with `parse-diff` and renders each line's code as a plain span. The diff refetches every 3 seconds while an attempt is open, and every refetch builds new parsed objects.

## Decisions

**highlight.js, core plus a fixed language set.** It is synchronous, so the render path stays as it is, and it emits escaped HTML with class names that CSS maps to tokens. Shiki was rejected: it is async and heavier, and its themes carry their own colours. The set covers what this repo and typical targets use: rust, typescript, javascript, json, css, xml (html), markdown, yaml, ini (toml), bash, python, go, csharp, sql, diff. Languages are registered through `highlight.js/lib/core` so the rest are not bundled. The extension maps to a language name in a small table; a missing entry means plain text.

**Highlight a hunk as two blocks, not line by line.** Each hunk is rebuilt as an old side (context and deleted lines) and a new side (context and added lines), and each side is highlighted whole. A multi-line comment or string inside the hunk then colours every line correctly, and a deleted line is coloured with the code it came from. The output is split at newlines, closing and reopening open spans, so each line gets its own markup. A hunk that begins inside a comment or string defined before it will mis-colour its first lines. This is accepted: the diff carries only the hunks, and fetching whole files is a larger change.

**Cache by language and text.** A refetch every 3 seconds re-parses the diff, so the per-hunk result is cached in a module-level map keyed by language and side text. An unchanged hunk costs a lookup. The map is cleared when it passes a fixed size, which bounds memory without eviction logic.

**Colour through tokens.** Rules in `app.css` map `hljs-*` classes to `--cat-*` and `--muted-foreground` for comments, so both themes follow the tokens. Keywords use mauve, strings green, numbers and literals peach, titles blue, types yellow, built-ins teal, comments muted. None uses red, which belongs to deletions. Syntax colour sits on top of the add and delete row tints, so the tint is still readable.

**Safety.** highlight.js escapes the source, and the output is set as inner HTML only for the code cell. A source line cannot inject markup.

## Risks

- The mauve, green and peach tokens must stay legible on both the add tint and the delete tint in Latte and Mocha. This is checked by eye in the gallery in both themes.
- Bundle size grows by the core and the chosen languages, which the embedded page absorbs.
