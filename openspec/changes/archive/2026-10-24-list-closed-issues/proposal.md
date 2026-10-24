## Why

`fx issues` lists only open issues, so a person cannot see recently completed work without leaving for GitHub (#37).

## What Changes

- `fx issues --closed` lists the repository's closed issues instead of the open ones, most recently closed first, in the same table.
- Closed rows carry no status text: a closed issue is never shown as `not triaged`, `needs you`, `stale` or any other action.
- Without `--closed`, output is unchanged. `fx triage --all`, bare `fx` and every other command still see only open issues.
- The `--help` text and README describe the option.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli`: `fx issues` gains `--closed`.

## Impact

- `src/main.rs`: the flag and its help text.
- `src/issues.rs`, `src/gh.rs`: choose the state, fetch the closed date, order and render closed rows.
- `examples/fake_gh.rs`, `tests/foundation.rs`: the fake `gh` honours `--state`; a test covers the option.
- `README.md`: the `fx issues` section.
