## Why

Unit tests with a scripted agent prove factory's plumbing, not that real bots turn real issues into working commits. A small set of evals, run periodically with real agents, shows whether the whole system works, and whether a change to a brief or skill made it better or worse.

## What Changes

- `evals/<case>/`: a tiny project, an issue, what triage should decide, and a hidden check run on the result.
- `just eval [case...]`: runs each case end to end with the person's real agents against a fake `gh`, grades it, and appends a row to `evals/results.tsv`: time, commit, case, pass, verdict, final stage, cost and seconds.
- Three cases to start, from the meks app's: a clear bug, a feature, and an issue that needs information.
- `FACTORY_YES=1`: answers every prompt with yes or the recommended option, so evals run without a person.

## Capabilities

### New Capabilities
- `evals`: the eval cases, the runner, and the results.

### Modified Capabilities

None.

## Impact

Costs real money per run, so it is never part of `just check`. Needs the commands from the other changes.
