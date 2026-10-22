## Context

`drive::shape` and `drive::build` are thin wrappers over `start` and `drive`. The only real gap is that `--skip-approval` is handled only inside the shaper step, so a change already at `Next::Approve` prompts anyway.

## Decisions

- **One entry point, `drive::go(ctx, number, skip_approval, yolo)`.** Check `log::live` first. `yolo` with a live change refuses, naming `fx go {n}`. `yolo` with none starts a yolo change. No live change and no yolo runs today's shape flow (reuse a fresh `ready` verdict, else triage and stop unless ready, then lock, `start`, `drive`). A live change takes the lock and calls `drive`. A live change never re-triages.
- **Skip at the approval step.** In the `Next::Approve` arm, when `skip_approval` is set, append `Approved { automatic: true }`, print the summary and estimate as the shaper path does, and continue. The fold in `src/change.rs` treats both approvals alike, so it is untouched. The assignee is only set on a manual yes, as in the automatic path today.
- **Flags.** `--skip-approval` conflicts with `--yolo` through clap, the smallest rejection.
- **Triage's offer** calls `drive::go(ctx, issue, false, false)`; prompt text becomes `Start it now?`.
- No aliases and no deprecation shim: `shape` and `build` become unknown commands.
