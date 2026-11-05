## Why

A person reviewing a proposal on the Spec tab has to read it all on screen. Reading the open document aloud, with the spoken word marked, lets them listen and follow along (#230).

## What Changes

- The Spec tab gains Read, Pause/Resume and Stop controls and a Speed control for the open document, using the browser's built-in speech (`speechSynthesis`). No server or new dependency.
- The word being spoken is highlighted in the rendered document, in both themes, and the highlight clears when reading stops or ends.
- Switching documents, leaving the tab, or the document's text changing stops the reading.
- When the browser cannot speak, the controls are disabled.

## Capabilities

### Modified Capabilities
- `ui`: the Spec tab reads the open document aloud at a chosen speed and highlights the spoken word.

## Impact

- `ui/src/components/Spec.tsx`, `ui/src/components/Markdown.tsx` (expose the rendered element), a new `ui/src/lib/speech.ts` hook, and the highlight style in the UI stylesheet.
- Tests beside the components.
