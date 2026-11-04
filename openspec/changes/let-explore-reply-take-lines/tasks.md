## 1. Reply box

- [ ] 1.1 In `ExploreChat.tsx`, replace the reply `<input>` with a `<textarea rows={1}>` styled like the Issues textarea (`[field-sizing:content]`, a `max-h` cap, no manual resize), keeping `id`, the "Reply" label, `disabled` and the placeholder; check against the design-language skill
- [ ] 1.2 Send on Enter unless Shift is held or `isComposing`, calling `preventDefault` so no line break is inserted
- [ ] 1.3 Keep the Send button aligned to the box's bottom edge as it grows

## 2. Tests

- [ ] 2.1 In `Explore.test.tsx`, change the `HTMLInputElement` casts to `HTMLTextAreaElement`
- [ ] 2.2 Add a test that Shift+Enter does not send, and one that Enter during composition does not send; keep the Enter, busy and failed-send tests passing with multi-line text in one

## 3. Finish

- [ ] 3.1 Add an Added line to `Unreleased` in `CHANGELOG.md`, ending `(#207)`
- [ ] 3.2 Run `just ui-test` and `just design-check`
