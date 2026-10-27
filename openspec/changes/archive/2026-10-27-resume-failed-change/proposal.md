## Why

A failed change can only be dropped. The work done so far is thrown away, or the person fixes the branch by hand outside fx. A person should be able to resume it with notes.

## What Changes

- New log event `resumed { notes }`. A change that failed in the build goes back to the lead with the notes as its trouble and a fresh trouble budget (`limits.lead_steps`); a change whose proposal failed to validate goes back to propose with the notes, as a revision does.
- `fx go N` on a failed change shows the reason and asks `[r]esume with notes / [o]pen / [d]rop / [l]ater`. Without a terminal it exits as today.
- The UI's panel for a failed change offers Resume beside Drop; it opens a notes field and sends the notes through `decide`.
- `fx issues` shows a failed change as `failed · fx go N`.
- Tests that a failed change stays live and is never started by `fill`, and that the floor shows it as failed.
- `docs/concepts.md` describes resuming and `resumed`.

Out of scope: resuming without notes or automatically; resuming a dropped or merged change.

## Impact

- `src/log.rs`, `src/change.rs`, `src/drive.rs`, `src/api.rs`, `src/issues.rs`, `src/ui.rs` (test)
- `ui/src/components/AgentPanel.tsx`, `ui/src/components/Floor.test.ts`, `ui/src/lib/events.ts`
- `docs/concepts.md`
- Specs: `change`, `event-log`, `ui`, `cli`
