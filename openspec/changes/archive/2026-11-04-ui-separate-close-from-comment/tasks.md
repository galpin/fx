## 1. Separator

- [x] 1.1 In `Reader` in `ui/src/components/Issues.tsx`, render `<hr className="border-border" />` (a native `hr` has the separator role) inside the `!issue.live` block, before the Close button row, so both appear and disappear together.
- [x] 1.2 Add a test in `ui/src/components/Issues.test.tsx`: the separator shows with Close on an open issue and is absent for an issue with a live change.
- [x] 1.3 Run the UI tests and typecheck; check the reader in Latte and Mocha.
