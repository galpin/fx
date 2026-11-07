## 1. Scoring

- [x] 1.1 Add `src/score.rs`: a pure `score(records, reverts, followups)` that folds the records into changes, takes each change's decision and time, and returns a score (right, false safe, false unsafe, unscored) per level; table tests for every row of the design's table
- [x] 1.2 Revert and follow-up matching in the same module: `#<n>` with no digit after, issue or pull request number, 14-day window after the decision; tests for `#2510`, day 15 and a commit before the decision

## 2. Reading reverts and follow-ups

- [x] 2.1 Read base-branch commits (hash, time, message) with one `git log`, keeping subjects that start with `Revert`; read issues with `Gh::list("all")` filtered to `bug`; read both only when a change could flip, and warn instead of failing; test with a fake `gh` and a temporary repository

## 3. Command

- [x] 3.1 Add `Gate { Report }` to `Command` in `src/main.rs` and print the table with `out::row` and `out::total`; test the output, the empty case and the piped output

## 4. Docs

- [x] 4.1 Describe the score and the report in `docs/concepts.md` next to the gate
- [x] 4.2 Add an Added line to `Unreleased` in `CHANGELOG.md` ending `(#243)`
- [x] 4.3 Confirm the `the_fx_skill_names_only_commands_and_flags_that_exist` test and `skills/` need no change for `fx gate report`
