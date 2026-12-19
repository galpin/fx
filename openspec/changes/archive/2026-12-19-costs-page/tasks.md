## 1. The comment

- [x] 1.1 In `record_cost`, put `cost`'s lines as a JSON array in the marker, with a test that the comment's marker parses and holds exact tokens and a `null` for an unpriced model.

## 2. The command

- [x] 2.1 Have `tests/fakes/gh` list closed issues with a label, with their comments.
- [x] 2.2 Add `costs` to `plugin/scripts/cost.sh` and the `costs` command to `plugin/scripts/fx.sh`: list merged issues, backfill those with no marker and records on disk, write the page to `<FX_HOME>/<owner>__<repo>/costs.html`, open it or print its path, and say how many issues were left off.
- [x] 2.3 Tests: rows and the totals row from two comments; an empty Proposal cell; an unpriced stage; an escaped title; an open issue and an unmerged closed one have no row; the backfill posts once over two runs; an issue with no records is counted and left off.

## 3. Words

- [x] 3.1 Add `plugin/skills/costs/SKILL.md` and `plugin/evals/trigger-costs/`.
- [x] 3.2 Add `fx:costs` to `README.md`'s command table and features, a CHANGELOG line under Added, and a step to `tests/sandbox/README.md`.

## 4. Check

- [x] 4.1 Run the tests, shellcheck, both `claude plugin validate` commands and the trigger evals.
- [x] 4.2 Run `fx.sh costs` from this branch against this repository, which backfills #311, #314, #315 and #319, and look at the page.
