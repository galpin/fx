## Why

An idea added from the command bar is triaged, but the issue reader does not show it. The bar calls the triage route itself, outside the page's `triaging` list, so the reader keeps offering Queue and Triage and a person can start a second triage of the same issue. The `q` shortcut has the same gap. (#186)

## What Changes

- The command bar's triage request runs through the page's `triaging` list, so the reader shows "Triaging…" in place of Queue and Triage, and `q` does nothing, while it runs.
- The bar's own row still shows "Triaging…", the verdict and any error as before.

## Capabilities

### Modified Capabilities

- `ui`: the command bar's triage marks the issue as triaging in the reader.

## Impact

`ui/src/App.tsx`, `ui/src/components/CommandBar.tsx`, a test, and a line in `CHANGELOG.md`. Explore's "File and triage" is not changed: it does not share this cause.
