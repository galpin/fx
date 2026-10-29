## Why

When `fx add` triages a new idea as needs info, the person must find the verdict comment and reply on GitHub. `fx triage <n>` already asks the questions in the terminal, so `fx add` should too.

## What Changes

- `fx add` given exactly one idea, from a terminal, asks the triager's questions when triage ends in needs info. It posts the answers as one comment and triages again, and repeats while the verdict is needs info.
- Choosing later leaves the issue filed and needs info, with nothing posted.
- With several ideas, or without a terminal, `fx add` behaves as before. It still never asks `Start it now?`.
- The answer-and-retriage loop is shared by `fx triage` and `fx add` rather than copied.

## Impact

- `src/main.rs`: share the loop; `add_all` tells `add_one` whether it is the only idea.
- `tests/triage.rs`: tests for `fx add`.
- `openspec/specs/cli/spec.md`: the `fx add` requirement.
