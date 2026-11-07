## Why

The review-required skill sets the gate, and a prompt edit can loosen it without anyone noticing. #243 scores each past decision against what the person did, and #240 keeps each attempt's commit, so the skill can now be re-run over past changes and checked against those scores.

## What Changes

- Add `fx gate replay`, run by hand after the skill changes. It re-runs the skill over every scored change that has a kept `head`, and lists where its verdict is looser than the change's #243 score. False safes are marked, each with a row ready to paste into the skill's worked examples.
- It reuses `score.rs` for the reference outcome; there is no second outcome rule.
- It is not part of `just check` or CI, and it calls the model, so it costs money.
- Add worked examples to `skills/review-required/SKILL.md` as replays find false safes. This change adds none, because the finds depend on the person's log.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `review-gate`: a replay of the skill over scored changes.
- `cli`: the `fx gate replay` command.

## Impact

- `src/score.rs`: scoring also returns which change each score is for.
- `src/replay.rs` (new), `src/main.rs`: the command.
- No new event or setting. The replay writes nothing to the log or the ledger.
