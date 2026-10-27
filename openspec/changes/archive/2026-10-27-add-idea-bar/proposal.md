## Why

Filing an issue means writing a title and a body. A person with an idea wants to type one line, have factory file and triage it, and add the next one without stopping.

## What Changes

- `fx add <idea>...` files each idea as an issue, then triages it as `fx triage <n>` does, without the `Start it now?` prompt. Ideas run in turn; a failure is reported, the rest still run, and the exit code is `1`. An issue whose triage fails stays filed and shows as `not triaged`.
- The title is the idea's first line, cut at a word boundary under 72 characters. The body is the rest of the idea, empty for a one-line idea.
- The page gets a **+** button before the terminal toggle, with `N` as its shortcut, that opens an add bar over either view. The bar has one field with an **Add** chip. Enter adds the idea through `POST /api/issues` then `POST /api/issues/:n/triage`, clears the field and keeps the bar open; Esc closes it. Under the field it lists the issues added since it opened, with "Triaging…" until the verdict lands.
- `⌘K` is reserved in the keymap and opens nothing. Enter adds only while the Add chip shows.
- `README.md` and `docs/design/README.md` document all of it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `cli`: `fx add`.
- `ui`: the add bar, its header button and the `N` key.

## Impact

- `src/idea.rs` (new): split an idea into title and body.
- `src/main.rs`: the `Add` command.
- `ui/src/lib/idea.ts` (new): the same split for the page, with a test.
- `ui/src/components/AddBar.tsx` (new), `Header.tsx`, `App.tsx`, `ui/src/lib/keys.ts`.
- `ui/src/stories/Panels.stories.tsx`: the bar in the gallery.
- `README.md`, `docs/design/README.md`.

## Design references

`docs/design/README.md`: Layout reference (Header), Keymap, Glossary, Colour rules. Mockups: the "fx add in the UI" row, board A (https://claude.ai/artifact/GLDrRaymAeuYeh9AvtAe7H); the proposer could not open it, so the builder follows the issue's text.

## Fidelity

Follow the design language skill; check with `just design-check`.
