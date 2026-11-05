## 1. Backlog list

- [x] 1.1 `ui/src/lib/issues.ts`, `ui/src/App.tsx`, `ui/src/components/Issues.tsx`: drop `inBacklog`; the Backlog list, its count, the empty state and the default selection use every open issue; `bun run test` passes.
- [x] 1.2 `ui/src/components/Issues.tsx`: show "queued N" in muted text on a queued row, and the dot with the stage or "needs you" on a live row; `ui/src/components/Issues.test.tsx` covers a queued row, a running row, a needs-you row, the count, and that the Running and Queue lists are unchanged.

## 2. Docs

- [x] 2.1 `docs/design/README.md`: the Backlog glossary row reads "Every open issue, with where it stands".
