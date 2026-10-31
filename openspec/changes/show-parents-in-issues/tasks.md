## 1. Server

- [x] 1.1 In `list` (`src/api.rs`), build `parent` for each `fx: parent` issue: `Gh::sub_issues`, `parent::parse` (empty outline on error), `parent::status`, sub-issue `state`/`phase`, `usd` from `ctx.log.costs()`
- [x] 1.2 Set `partOf` on open sub-issues of listed parents
- [x] 1.3 Test in `tests/ui.rs` with the fake `gh`: seed a parent with merged, running, queued and dropped sub-issues and Later lines; assert `parent`, `partOf`, `usd`, and no sub-issue call for other issues

## 2. Types and fixtures

- [x] 2.1 Add `Parent` and `partOf` to `ui/src/lib/issues.ts`; add sample parents to `ui/src/lib/fixtures.ts`

## 3. Backlog

- [x] 3.1 Keep the backlog flat in `Issues.tsx`, with "part of #N" on sub-issue rows and `merged/total` on the parent row; extend `Issues.test.tsx`

## 4. Reader

- [x] 4.1 Parent reader: chip, segmented bar, status line with cost, outline cards, sub-issues, Later lines, disabled Explore ("Coming soon")

## 5. Running and Queue

- [x] 5.1 Build a `partOf` map in `App.tsx`, pass it to `Running.tsx`, and show "part of #N" on run and queue rows

## 6. Finish

- [x] 6.1 Ladle stories in `ui/src/stories/` for a parent in the backlog and in the reader
- [x] 6.2 CHANGELOG line under Added (#147)
- [x] 6.3 `cargo test`, `cargo clippy -- -D warnings`, `just ui-test`, `node .claude/skills/design-language/scripts/check.mjs --changed`
