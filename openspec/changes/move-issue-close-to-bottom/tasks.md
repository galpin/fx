## 1. Reader

- [ ] 1.1 In `Issues.tsx`, remove the header Remove button and the inline confirmation row; add a Close button at the end of the Description and comments section, shown when `!issue.live`.
- [ ] 1.2 Add the confirmation dialog per design.md: backdrop, Cancel and Close, Esc and backdrop click cancel, focus on Cancel then back to the button; confirming calls `onRemove(issue.number)`.

## 2. Tests and checks

- [ ] 2.1 Rewrite "asks before removing, then removes the issue" in `Issues.test.tsx`: Close opens the dialog, Cancel and Esc leave it without calling `onRemove`, confirming calls it with the number.
- [ ] 2.2 Update "offers no Remove on an issue with a live change" to Close, and assert the header has no Remove.
- [ ] 2.3 Run `just ui-test` and `just design-check`.
