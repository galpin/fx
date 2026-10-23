## Why

"Shape" is Shape Up jargon that developers don't use, and it is the only word in the chain that doesn't match what its stage makes. The stage writes a proposal, the status after it is `proposed`, and OpenSpec calls the step propose.

## What Changes

- The stage `shape` becomes `propose`, and the chain reads: triage, queue, propose, approve, build, verify, review, verify, message, merge.
- The status and label `shaping` / `fx: shaping` become `proposing` / `fx: proposing`.
- The role `shaper` becomes `proposer`, in settings, skills, briefs and prompts. The brief `briefs/shaper.md` becomes `briefs/proposer.md`.
- The event `shaped` becomes `proposed`, and the UI's `shape` lane becomes `propose`.
- README, docs/concepts.md, specs, tests, `examples/fake_gh.rs`, `examples/eval.rs` and the evals use the new names.
- `fx init` renames an existing `fx: shaping` label to `fx: proposing` with `gh label edit`, behind the confirmation it already asks for labels. Issues that carry the label keep their stage.
- A settings file with a `shaper` role key fails to load, and the error names `proposer`.
- Event logs written before the rename still load. The old names `shaped`, `shape` and `shaper` are read as the new ones. Nothing writes them.
- Not changed: the `fx shape` command (#18), the plain English verb "shape", archived changes, and the bundled skills that use the verb.

## Capabilities

### New Capabilities

### Modified Capabilities

- `change`: approval, skipping approval, split and `fx go` say propose, proposing and proposer.
- `triage`: the notes are for the proposer, and the offer to start is "Offer to propose".
- `github`: the stage label example moves from proposing to proposed.
- `merge`: the draft pull request follows a change that is proposed.
- `init`: init renames `fx: shaping` to `fx: proposing`.
- `settings`: a `shaper` role key is refused and names `proposer`.
- `event-log`: lines written with the old names still load.

## Impact

- `src/`: `report.rs`, `gh.rs`, `drive.rs`, `change.rs`, `log.rs`, `skills.rs`, `bot.rs`, `init.rs`, `triage.rs`, `merge.rs`, `settings.rs` (test only).
- `briefs/`: `shaper.md` renamed to `proposer.md`; `triager.md` and `skills/triage-issue/SKILL.md` say proposer.
- `ui/src` and the committed `ui/dist`, rebuilt with `just ui`.
- `tests/`, `examples/fake_gh.rs`, `examples/eval.rs`, the docs and the specs above.
- Existing projects: one label is renamed on the next `fx init`; settings files that name `shaper` must be edited.
