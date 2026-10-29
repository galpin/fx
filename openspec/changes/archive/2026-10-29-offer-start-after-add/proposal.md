## Why

`fx add` files and triages an idea, then stops, so the person must run `fx go <n>` themselves. `fx triage <n>` already offers `Start it now?` after a ready verdict; `fx add` with one idea should too.

## What Changes

- `fx add` given exactly one idea, with a terminal, asks `Start it now? [y]es / [n]o` when the final verdict is ready. This includes a verdict that was needs info and became ready after the person answered the questions. Yes carries on as `fx go <n>`; no leaves the issue ready.
- With several ideas, without a terminal, or when the verdict is not ready, `fx add` asks nothing.
- The UI add bar is unchanged.
- The cli spec, `README.md`, tests and `CHANGELOG.md` stop saying `fx add` never asks `Start it now?`.

## Impact

- `src/main.rs`: `add_one` and `triage_one` share one step for the offer.
- `openspec/specs/cli/spec.md`, `README.md`, `CHANGELOG.md`, `tests/triage.rs`.
