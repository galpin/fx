## Context

The routes exist: `POST /api/issues` takes `title` and optional `body` and answers `{number}`; `POST /api/issues/:n/triage` runs the triager and answers `{}`. `Command::Triage` goes through `triage_all`, whose per-issue step also holds the `Start it now?` prompt.

## Decisions

- **Two splitters, one rule, same cases.** The CLI and the page each split an idea (Rust `idea::split`, TypeScript `idea.ts`). The routes stay unchanged, as the issue asks. Both are tested against the same table of cases: the first line is the title; a title over 72 characters is cut at the last space at or before 72, or at 72 when the line has none; the body is the rest of the idea trimmed, including the tail of a cut first line, so no text is lost. Blank ideas are refused (CLI: error for that idea; page: Enter does nothing).
- **`fx add` reuses `triage::triage`, not `triage_one`.** It calls `gh.create_issue`, prints `added #N`, then `triage::triage`, which already prints the verdict and the URL. A failed triage is an error for that idea after the issue is filed, so it stays filed and `fx issues` shows `not triaged`. The carry-on loop mirrors `triage_all`: report `#N: error`, count failures, bail with "N of M ideas could not be added" at the end. A create failure has no number, so it is reported with the idea's title.
- **The page reads the verdict from the refetched issues.** The triage route answers `{}`, so after it returns the bar reloads the issues and shows that issue's title and its kind or stage label. No route changes. If triage fails, the row shows the error and the issue remains in the backlog.
- **Adds run concurrently in the page.** Enter clears the field at once and each idea runs create-then-triage on its own, so a person can add several in a row. The list is component state; closing the bar drops it.
- **Keys.** `N` is bound in `useKeys`, which already ignores typing in inputs. `Meta+k` is a reserved entry handled before the modifier guard so it is swallowed and does nothing. `binding` returns early on `metaKey`, so the reservation is a small explicit branch in `handleKey` and is tested.
- **Mode chip.** The bar takes a `mode` of `'add'` today; Enter submits only when a mode is set, so the future command bar is the same component without the chip.

## Risks

- The two splitters can drift. Mitigated by the shared case table in both tests.
- Concurrent triage runs in the page contend for the same agent budget as the reader's Triage; they use the same route, so behaviour is as already specified.
