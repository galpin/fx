## 1. Splitting an idea

- [x] 1.1 `src/idea.rs`: `split(&str) -> Option<(String, String)>` (None when blank), with unit tests for one line, several lines, a long line cut at a word, a long line with no space, and blank.
- [x] 1.2 `ui/src/lib/idea.ts`: the same function, with vitest cases that mirror 1.1.

## 2. `fx add`

- [x] 2.1 `src/main.rs`: `Add { ideas: Vec<String> }` (required) and `add_all`, which files each idea with `gh.create_issue`, prints `added #N`, runs `triage::triage`, reports failures and carries on, and bails with the count at the end. No prompt.
- [x] 2.2 Test with the fake `gh` and scripted agent: two ideas, one triage failing; the exit is non-zero, both issues are filed, and the failed one shows `not triaged` in `fx issues`; a ready one prints the number, verdict and URL, and no prompt appears.

## 3. The add bar

- [x] 3.1 `ui/src/lib/keys.ts`: `N` opens the bar; `Meta+k` is reserved and does nothing; test that `N` does not fire while typing and `⌘K` is swallowed.
- [x] 3.2 `ui/src/components/AddBar.tsx`: field with Add chip, Enter adds (create, then triage, then reload and read title and kind/stage), clears and stays open, Esc closes, list of added issues with "Triaging…" or the verdict, errors per row. Use the design language skill.
- [x] 3.3 `Header.tsx` and `App.tsx`: **+** button before the terminal toggle (`title="Add (N)"`), the bar over both views; Esc closes the bar before other layers.
- [x] 3.4 Add the bar to the Ladle gallery with sample data, light and dark; run `just design-check` and `just ui-test`.

## 4. Docs

- [x] 4.1 `README.md`: `fx add` in the Commands table and an `### fx add` section with its anchor.
- [x] 4.2 `docs/design/README.md`: header layout (**+**), keymap (`N`, `⌘K` reserved), glossary row "Add".
- [x] 4.3 `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt`.
