## Why

fx assumes OpenSpec in every repository: the change agent proposes with `openspec-propose`, triage and review judge `spec` against `openspec/specs/`, `fx check` fails without the `openspec` CLI and OpenSpec's skills, and the README's setup says to run `openspec init`. A repository that doesn't use OpenSpec can't use fx without adopting it.

## What Changes

- Whether the repository has an `openspec` folder at its root decides whether fx uses the OpenSpec workflow.
- Without one, the change agent writes no proposal and asks for no approval: it goes straight to building from the issue, as for `spec: no`.
- Without one, triage and review write `spec: n/a`, and the change agent reads `spec: n/a` as it reads `spec: no`. `human` is unchanged.
- Without one, `fx check` leaves out OpenSpec's skills and the `openspec` tool, and says the repository doesn't use OpenSpec.
- The README says OpenSpec is optional, what fx does with and without an `openspec` folder, and makes `openspec init` an optional install step.
- Unchanged: the reviewer checks against an OpenSpec change only when the branch adds one, and `fx merge` archives only proposals under `openspec/changes/`, so both already work without OpenSpec.

The check is a sentence in each agent's instructions, which already read the repository, plus `[[ -d $root/openspec ]]` in `fx check`. Nothing in `fx.sh` reads the `spec:` line.

## Capabilities

### New Capabilities

- `openspec-optional`: when fx uses the OpenSpec workflow and what it does without it.

### Modified Capabilities

- `check`: OpenSpec's skills and tool are needed only in a repository with an `openspec` folder.

## Impact

- `plugin/skills/go/references/change.md`, `plugin/skills/go/SKILL.md`.
- `plugin/skills/triage/SKILL.md`, `plugin/skills/triage/references/review-required.md`, `plugin/skills/review/references/reviewing.md`.
- `plugin/scripts/fx.sh` (`check`) and `tests/fx.test.sh`.
- `plugin/evals/`: the triage eval's sandbox gets an `openspec` folder, and a new case checks `spec: n/a` without one.
- `README.md`, `tests/sandbox/README.md`, `CHANGELOG.md`.
