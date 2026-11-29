## 1. Instructions

- [x] 1.1 In `plugin/skills/go/references/change.md`, skip the proposal when the repository has no `openspec` folder or the `spec:` line says `n/a`, and build from the issue; update the summary in `plugin/skills/go/SKILL.md`.
- [x] 1.2 In `plugin/skills/triage/references/review-required.md`, define `spec: n/a` for a repository with no `openspec` folder; allow `n/a` in the comment formats in `plugin/skills/triage/SKILL.md` and `plugin/skills/review/references/reviewing.md`.

## 2. Script

- [x] 2.1 In `fx check`, list OpenSpec's skills and the `openspec` tool only when the repository has an `openspec` folder; otherwise print that it doesn't use OpenSpec.
- [x] 2.2 Tests in `tests/fx.test.sh` for both cases; give the existing OpenSpec tests an `openspec` folder.

## 3. Docs

- [x] 3.1 README: OpenSpec is optional; what fx does with and without an `openspec` folder; `openspec init` an optional install step; the skills table and tools line say OpenSpec is needed only with the folder.
- [x] 3.2 `tests/sandbox/README.md` if it says OpenSpec is required; a CHANGELOG line under Changed.

## 4. Check

- [x] 4.1 Give `triage-clear-bug`'s sandbox an `openspec` folder, and add `triage-no-openspec`, which checks triage writes `spec: n/a` in a repository without one.
- [x] 4.2 Run the tests, shellcheck, `claude plugin validate ./plugin` and `bash tests/evals.sh --tag triage`.
