## 1. Share the triaging list

- [x] 1.1 In `ui/src/App.tsx`, add `track(n, run)` that adds `n` to `triaging`, awaits `run()` and removes `n` in a `finally`; make `triage` use it; pass `track` to `CommandBar`.
- [x] 1.2 In `ui/src/components/CommandBar.tsx`, take `track` as a prop and wrap the triage request in it.
- [x] 1.3 Add a test that an issue added from the bar shows "Triaging…" in the reader, with no Queue or Triage, until the triage ends, and that a failed triage clears it.
- [x] 1.4 Add a Fixed line to `Unreleased` in `CHANGELOG.md` ending `(#186)`.
- [ ] 1.5 Run `just ui-test` and `just design-check`.
