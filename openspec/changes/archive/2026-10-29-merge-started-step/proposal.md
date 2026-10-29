## Why

A merge runs for minutes under the change's lock, but the log says nothing until `merged`, so the change stays at the merge stop. The floor lists a merging change under "needs you" as "merging", and labels a terminal waiting at **Merge?** "merging" too, though nothing is merging.

## What Changes

- Log `merge_started` when the person chooses merge (CLI prompt, `fx merge N`, UI), before the fetch and rebase.
- Folding `merge_started` gives a merging step: lane `merge`, no stop, until `merged`. A later failure, check result, `messaged` or `resumed` event replaces it, as today.
- A merging step with no process driving it is stopped. `fx merge N`, `fx go N` and the UI's Merge carry it on, straight to the merge without the **Merge?** prompt.
- The floor shows three states: at the merge stop and not driven, "needs you · Ready for review"; at the merge stop and driven, "needs you · waiting in a terminal"; merging and driven, "working · merging".

## Capabilities

### Modified Capabilities

- `event-log`: the `merge_started` event.
- `merge`: the event is logged before the rebase, and an interrupted merge resumes.
- `ui`: the floor's merge states.

## Impact

`src/log.rs`, `src/change.rs`, `src/merge.rs`, `src/drive.rs`, `src/api.rs`, `ui/src/lib/runs.ts`, `CHANGELOG.md`. Old logs load unchanged. Other stops are out of scope.
