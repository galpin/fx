## 1. Link the rows

- [x] 1.1 `Parent.tsx`: `ParentReader` takes `listed` (the issue numbers in the backlog) and `onSelect`; a sub-issue row in `listed` renders its number and title as a focusable link-styled button calling `onSelect(number)`, others stay plain text. `Issues.tsx` passes both.
- [x] 1.2 `Issues.test.tsx`: activating a listed sub-issue's row calls `onSelect` with its number; a merged sub-issue not in the list has no link. `npm test` in `ui` passes.
