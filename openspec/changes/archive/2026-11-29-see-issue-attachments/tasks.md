## 1. Instructions

- [x] 1.1 In `plugin/skills/triage/references/triage-issue.md`, say how to download and open attachments with `gh api`, and give up on one only when that fails.
- [x] 1.2 Add the same download step to `plugin/skills/go/references/change.md`, where it re-reads the issue, and to `plugin/skills/review/references/reviewing.md`.
- [x] 1.3 Add a CHANGELOG line under Added.

## 2. Check

- [x] 2.0 Add the `triage-screenshot` eval: in its sandbox `gh` isn't logged in, so triage must try `gh api` on the screenshot, then say it couldn't see it and describe nothing it shows. Document running it in `AGENTS.md` and `tests/evals.sh`.
- [x] 2.1 Run the tests, shellcheck, `claude plugin validate ./plugin` and `bash tests/evals.sh --tag triage` and the `triage-screenshot` case.
- [x] 2.2 By hand, download #72's screenshot with `gh api` and open it, since the eval can't log `gh` in.
