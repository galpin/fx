## 1. State and helpers

- [ ] 1.1 `ui/src/lib/explore.ts`: the state types, the title fold and action lines; unit tests for add, remove after add, move with `as`, edit with a new title, and a move with no position.
- [ ] 1.2 `ui/src/lib/fixtures.ts`: explore states idle, busy and with refusals, built from the #140 parent fixtures.

## 2. Components

- [ ] 2.1 `Breakdown.tsx`: filed, Next and Later, the selection bar; story in `Panels.stories.tsx`.
- [ ] 2.2 `ExploreChat.tsx`: messages, action lines, refusals, working dot, reply box; stories for idle, busy and with refusals.
- [ ] 2.3 `Explore.tsx`: header, tabs, Outline, Terminal, polling, send, close with the unfiled-drafts dialog.

## 3. Wiring

- [ ] 3.1 `Issues.tsx` enables Explore and `App.tsx` calls `POST`, holds the explored number, renders the workspace and closes it.

## 4. Checks

- [ ] 4.1 `just ui`, `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `just ui-test`, `openspec validate add-ui-explore-chat --strict`.
- [ ] 4.2 `node .claude/skills/design-language/scripts/check.mjs --changed` passes; check Latte and Mocha.
- [ ] 4.3 Add the line to `Unreleased` in CHANGELOG.md under Added, ending `(#149)`.
