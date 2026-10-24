## Why

The Changes tab shows each hunk line as plain text, so a reviewer reads code with no colour for keywords, strings or comments. Colouring by syntax makes a diff faster to read.

## What Changes

- The code in each hunk line of the Changes tab is coloured by the file's language, taken from its extension. The tints, line numbers and signs stay as they are.
- A file whose extension is not recognised shows as plain text, as now.
- Colours come from the existing `--cat-*` tokens, so they read in Latte and Mocha with no new colours.
- Adds one exact-pinned dependency, `highlight.js`, loaded as its core with a fixed set of languages.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the Changes tab colours hunk code by syntax.

## Impact

- `ui/package.json` and lock: `highlight.js`.
- `ui/src/lib/highlight.ts` (new) and its test; `ui/src/components/Changes.tsx` renders the coloured lines.
- `ui/src/styles/app.css`: rules mapping highlight classes to the tokens.
- `ui/src/stories/Panels.stories.tsx`: the Changes story shows a recognised and an unrecognised file.

## Design references

`docs/design/README.md`: Tokens and Colour rules. Syntax colours reuse `--cat-*`; red stays reserved for deletions, so no syntax class uses `--cat-red`.

## Simplicity

Left out: highlighting outside the Changes tab, intra-line word diffs, a language picker, and loading languages on demand.
