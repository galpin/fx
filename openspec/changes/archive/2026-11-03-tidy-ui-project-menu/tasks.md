## 1. Menu

- [x] 1.1 Remove the dot from the mark in `Controls.tsx`; keep the stir and the aria-label.
- [x] 1.2 Pass `view` to `Project`; open the menu at `top-12`, `w-[320px]` on Agents and `w-[268px]` on Issues.

## 2. Running card

- [x] 2.1 Pass `projectOpen` from `App.tsx` to `Agents` as `menuOpen`; fade the Running card out and back as designed.

## 3. Tests, docs

- [x] 3.1 Update any story or test that expects the dot; add a test that the card fades with the menu on Agents.
- [x] 3.2 Update the Floating groups line in `docs/design/README.md`.
- [x] 3.3 Check both views in the browser.
- [ ] 3.4 Run `just check`; the openspec step fails on `add-ui-running`, which this change does not touch.
