## 1. Select the new issue

- [ ] 1.1 `ui/src/lib/issues.ts`: `create` in `useIssues` resolves to the new number or `null`; `ui/src/lib/issues.test.ts` covers the number returned and `null` on failure.
- [ ] 1.2 `ui/src/App.tsx`: `onCreate` uses `create`, selects the number and resolves to whether it worked.

## 2. Checks

- [ ] 2.1 `just ui`, commit `ui/dist`; `openspec validate select-new-issue-after-create --strict` passes.
