## Why

fx marks each issue's stage with labels prefixed `fx:`, such as `fx: ready` and `fx: needs you`. The prefix is noise on every issue. Dropping it means repositories set up by an earlier fx need their labels renamed, or their issues lose their stages.

## What Changes

- **BREAKING** fx's labels lose the `fx: ` prefix: `needs info`, `parent`, `ready`, `queued`, `proposing`, `proposed`, `building`, `ready to merge`, `failed`, `merged`, `needs you` and `yolo`. fx creates, sets and reads only these names.
- fx tells its stage labels from others by the fixed list of stage names instead of the prefix: setting a stage removes any other stage label, and `fx:issues` takes the stage from the first stage label.
- `fx:init` upgrades a repository before creating missing labels. For each of fx's labels it finds `fx: <name>`:
  - when the repository has no `<name>` label, it renames `fx: <name>` to `<name>`, which keeps it on every issue and pull request;
  - when `<name>` exists already, it adopts it: it adds `<name>` to every issue and pull request, open or closed, labelled `fx: <name>`, then deletes `fx: <name>`.
  It prints what it renamed and merged. Running it again finds nothing to rename.
- README, skills, sandbox checklist, tests and triage evals use the new names. A CHANGELOG line under Changed says to run `fx:init` to rename existing labels.

## Capabilities

### New Capabilities

- `labels`: the labels fx uses for stages, and how `fx:init` brings a repository's labels up to date.

## Impact

- `plugin/scripts/fx.sh`: `label`, `go`, `init` and `issues`.
- `tests/fx.test.sh` and `tests/fakes/gh` (`label edit`, `label delete`, `issue list --label`, `pr list --label`, `pr edit`).
- `README.md`, `CHANGELOG.md`, `plugin/skills/{go,merge,triage,init}/SKILL.md`, `tests/sandbox/README.md`, `plugin/evals/triage-*`.
- A repository's own labels named like fx's (say, its own `ready`) become fx's: fx sets and removes them as stages. This is what the issue asked for.
