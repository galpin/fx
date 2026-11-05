## 1. List route

- [ ] 1.1 In `src/explore.rs`, add a function that returns one summary per open session, once each, skipping those closing; route it in `src/api.rs` as `GET /api/explore`. Test it in `tests/ui.rs`: two sessions, one begun from an idea, `drafts`, and gone after `DELETE`.

## 2. Hide

- [ ] 2.1 In `Explore.tsx`, add a Hide control beside Close and an `onHide` prop. In `App.tsx`, wire Hide, Esc and the scrim of the Explore `Dialog` to clear `exploring` without `DELETE`. Close keeps its confirmations. Extend `Explore.test.tsx`: Hide with unfiled drafts asks nothing and does not call `DELETE`.

## 3. Exploring section

- [ ] 3.1 Add the summary type to `ui/src/lib/explore.ts` and load `GET /api/explore` in `App.tsx` on mount and after begin, hide, close and a parent appearing.
- [ ] 3.2 Add an Exploring section component rendered in the Issues aside under Running; a row opens its session by route. Test the rows in a component test (number, "New exploration", drafts, busy, cost, click).

## 4. Docs

- [ ] 4.1 Update `docs/design/README.md` (Issues panel, Explore dialog Hide), add a CHANGELOG line under Added `(#212)`, and run `just design-check`, `just ui-test` and `cargo test`.
