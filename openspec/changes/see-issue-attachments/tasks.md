## 1. Instructions

- [x] 1.1 In `plugin/skills/triage/references/triage-issue.md`, say how to download and open attachments with `gh api`, and give up on one only when that fails. Add `Bash(gh api https://github.com/user-attachments/*)` to `allowed-tools` in `plugin/skills/triage/SKILL.md`.
- [x] 1.2 Add the same download step to `plugin/skills/go/references/change.md`, where it re-reads the issue, and to `plugin/skills/review/references/reviewing.md`.
- [x] 1.3 Add a CHANGELOG line under Added.

## 2. Check

- [x] 2.1 Run the tests, shellcheck, `claude plugin validate ./plugin` and `bash tests/evals.sh --tag triage`.
- [x] 2.2 Triage an issue with a screenshot in this repository (#72) and see it describe the image.
