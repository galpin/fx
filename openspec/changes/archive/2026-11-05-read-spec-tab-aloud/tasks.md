## 1. Speech hook

- [x] 1.1 Add `ui/src/lib/speech.ts`: `useReadAloud(ref, key)` that builds the text and node-offset map from the container's text nodes, speaks it, tracks `boundary` to set the `speaking` highlight, and exposes state (`idle|reading|paused`), `supported`, `read`, `pause`/`resume`, `stop`. Cancel and clear on unmount and when `key` changes. Unit test the offset mapping and the cleanup with a stubbed `speechSynthesis`.
- [x] 1.2 Let `Markdown` forward a ref to its container.

## 2. Controls and style

- [x] 2.1 In `Spec.tsx`, add Read, Pause/Resume and Stop controls in the document header (disabled when unsupported), keyed on the file path and text. Load the `design-language` skill for icons, copy and motion.
- [x] 2.2 Add `::highlight(speaking)` style with theme tokens for light and dark.
- [x] 2.3 Tests in `Spec.test.ts`/component test: controls, highlight set on boundary and cleared on stop/finish/file switch, disabled when unsupported.

## 3. Speed

- [x] 3.1 Add a `rate` to `useReadAloud` and a Speed select in `Spec.tsx`; changing it while reading resumes from the last spoken word. Test the rate, the restart and the disabled state.
