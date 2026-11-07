## Why

Agents may not use `--yolo` unless the person asks, and `AGENTS.md` requires OpenSpec for every change. The review gate (#242) now decides whether a change needs a spec, so both rules can follow that decision (#245, part of #238).

## What Changes

- `skills/fx/SKILL.md` allows `--yolo` when the person asks, or when the issue has no change yet and the gate decided the change needs no spec. `--yolo` refuses an issue that already has a change, so the rule cannot apply once one exists. `--skip-approval` stays as it is.
- `AGENTS.md` requires OpenSpec for every change unless the gate decided it needs no spec.
- Both files name the signal: the `spec:` line in the issue's latest fx comment (the review's if there is one, else triage's), returned with the comments by `fx show <n> --json`. `spec: no` means no spec is needed.
- Both files say that, in shadow mode, fx does not yet act on the decision; the agent reads it.

No code changes. No spec changes: the rules live in guidance files, not in `openspec/specs/`.

## Impact

- `skills/fx/SKILL.md`
- `AGENTS.md`
