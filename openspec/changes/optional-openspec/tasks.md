## 1. Instructions

- [ ] 1.1 In `plugin/skills/go/references/change.md`, skip the proposal when the repository has no `openspec` folder or the `spec:` line says `n/a`, and build from the issue; update the summary in `plugin/skills/go/SKILL.md`.
- [ ] 1.2 In `plugin/skills/triage/references/review-required.md`, define `spec: n/a` for a repository with no `openspec` folder; allow `n/a` in the comment formats in `plugin/skills/triage/SKILL.md` and `plugin/skills/review/references/reviewing.md`.

## 2. Script

- [ ] 2.1 In `fx check`, list OpenSpec's skills and the `openspec` tool only when the repository has an `openspec` folder; otherwise print that it doesn't use OpenSpec.
- [ ] 2.2 Tests in `tests/fx.test.sh` for both cases; give the existing OpenSpec tests an `openspec` folder.

## 3. Docs

- [ ] 3.1 README: OpenSpec is optional; what fx does with and without an `openspec` folder; `openspec init` an optional install step; the skills table and tools line say OpenSpec is needed only with the folder.
- [ ] 3.2 `tests/sandbox/README.md` if it says OpenSpec is required; a CHANGELOG line under Changed.

## 4. Check

- [ ] 4.1 Give `triage-clear-bug`'s sandbox an `openspec` folder, and add `triage-no-openspec`, which checks triage writes `spec: n/a` in a repository without one.
- [ ] 4.2 Run the tests, shellcheck, `claude plugin validate ./plugin` and `bash tests/evals.sh --tag triage`.
