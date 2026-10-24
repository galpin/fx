# Review checklist (judgement calls)

Go through the items that apply to the change.

## Meaning
- [ ] Primary fill is used only for the main action in its area.
- [ ] Signal (Peach) appears only for "needs you" (has a question, ready for review), as a dot, ring, border or pulse — never as text.
- [ ] Working (Teal) appears only for changes an agent is working on: floor swarms and trails, status dots, and the Running row's current-stage segment.
- [ ] Selection is shown with a muted fill and an outline, not a solid fill.
- [ ] Red appears only in diffs and bug labels.

## Layout and components
- [ ] Controls are 32px (icon/compact) or 36px (text buttons, header).
- [ ] Spacing follows "Shape and space" in `docs/design/README.md` (4px grid, 2px steps in compact controls, named exceptions); radius 6/8/12; pills only for counts and chips.
- [ ] New panels and lists put their first text 20px from their edge and start their heading 20px below the header.
- [ ] Icon buttons have an accessible label and a tooltip naming their shortcut, if any.
- [ ] Floating surfaces use `--input` borders and `--shadow-lg`; dividers use `--border`.
- [ ] The same thing looks the same everywhere (e.g. the Running/Queue panel is one component in both views; panel and workspace headers share geometry).

## Motion
- [ ] Every animated entrance has an exit that is the same animation reversed.
- [ ] Durations are micro/UI/spatial/scene tokens; easings are `--ease-ui` or `--ease-spatial`.
- [ ] Nothing loops except the needs-you pulse and the Teal work-in-progress sweep in the Running list.
- [ ] Reduced motion: no movement, states change instantly.

## Copy
- [ ] Terms match the glossary (Agents, Queue, Running, Has a question, Ready for review, Agent limit…).
- [ ] Short, sentence case, no exclamation marks, doesn't explain the UI.
- [ ] Counts use tabular numerals.

## Accessibility
- [ ] Keyboard reachable, visible focus ring (inset on segmented controls), shortcuts don't fire while typing.
- [ ] Focus returns somewhere sensible when a panel closes.
- [ ] Canvas content has a DOM equivalent; the canvas itself is `aria-hidden`.
- [ ] Works in Latte and Mocha.

## Simplicity
- [ ] Nothing was added that isn't in the change's scope or the feature inventory.
- [ ] Out-of-scope features from the inventory were not reintroduced.
