## Context

`fx.sh` recognises its stage labels by the `fx: ` prefix in three places: `label` (removes every other `fx: *` label), `go` (refuses `fx: parent` and `fx: needs info`) and `issues` (takes the first `fx: *` label as the stage). `STAGES` already lists the stage names without the prefix.

## Decisions

**The stage list replaces the prefix.** `label` removes any label in `STAGES` other than the new stage; `issues` takes the first label in the same list (repeated in the jq, as `kinds` already is). `needs you` and `yolo` aren't stages, so they need no special-casing any more.

**Migration lives in `init`, before creation.** For each wanted label `<name>` (from fx's twelve, not the kinds, which never had a prefix), if the repository has `fx: <name>` in any case:
- no `<name>`: `gh label edit "fx: <name>" --name "<name>"`. GitHub keeps the label on everything it was on, in one call.
- `<name>` exists: list issues and pull requests with `gh issue list --label "fx: <name>" --state all` and `gh pr list ... --state all`, add `<name>` with `gh issue edit`/`gh pr edit`, then `gh label delete "fx: <name>" --yes`. Deleting last means a failure partway leaves the old label in place, and running `init` again finishes the job.

Names are compared case-insensitively, as `init` already does, using the repository's actual spelling in the `gh` calls. After migration, `init` re-reads the labels and creates any still missing.

**No separate command.** Running `fx:init` again is the upgrade, as the issue chose.

## Risks

- A repository's own `ready`, `merged` or `failed` labels become fx's stages: `fx` will remove them when it sets another stage. Accepted in the issue.
- Adopting a label takes one call per issue. Fine for the repositories fx is used on; `--limit 1000` caps the listing.
