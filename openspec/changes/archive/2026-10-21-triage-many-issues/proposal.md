## Why

`fx triage` takes one issue number, so triaging a batch of new issues means one command per issue. A person should be able to name several on one command line.

## What Changes

- `fx triage` takes one or more issue numbers, such as `fx triage 1 2 3`.
- Each issue is triaged on its own, in the order given, with the same verdict, labels, body rewrite, comment and link as `fx triage <n>`.
- Duplicate numbers are triaged once.
- When an issue fails, for example because it has a live change, factory prints the error, carries on with the rest, and exits non-zero at the end.
- `Shape it now?` is offered only when exactly one issue was named, so a batch never stops for input or starts a shape.
- `fx triage <n>` with one number behaves as it does today.
- Not included: triaging every open issue without naming numbers, and several numbers for other commands.

## Capabilities

### Modified Capabilities
- `triage`: `fx triage` takes several issue numbers; the shape offer applies to a single issue.

## Impact

- `src/main.rs`: the `Triage` argument and its handler.
- `tests/triage.rs`: a test for several issues in one command.
- `README.md`: the `fx triage` section.
