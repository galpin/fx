## Context

`Event::Triaged` holds the triager's `sub_issues`. The proposer's split is only posted as a comment, then `discard()` logs `Dropped`. `gh.rs` already has `create_issue` (returns the number) but no `gh api` helper.

## Decisions

- **Log the proposer's split** as `Event::Split { sub_issues }`, appended before `discard()`. `fx split` reads the latest of a `Triaged` with state `split` or a `Split` event, so it never parses a comment.
- **Linking:** `POST /repos/{owner}/{repo}/issues/{parent}/sub_issues` takes the child's database `id`, not its number. After `create_issue`, read the id with `gh api repos/{owner}/{repo}/issues/{n} --jq .id`, then post it with `-F sub_issue_id=<id>`. Any failure in either call prints a warning and moves on; the child exists with its `Split from #N` line.
- **No duplicates:** each created child appends `Event::SubFiled { title, number }`. Filing skips titles with a `SubFiled` after the latest split, so a re-run or a run that failed halfway files only what is missing. When all are filed, `fx split` says so and exits `0`.
- **Unattended:** `out::choose` returns the first choice without a terminal or with `FACTORY_YES`. The prompt lists `no` first so an unattended run never files issues. It is asked only for a single issue number, like `Start it now?`.
- `fx split` refuses an issue whose latest verdict is not a split, saying to run `fx triage`. It does not need the issue to still be labelled.
