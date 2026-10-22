## Why

`fx issues` and `fx triage --all` decide whether an issue is triaged from the local log alone. On a computer with no log (or a different one) every triaged issue shows `not triaged`, and `--all` would triage them all again, though GitHub already carries each verdict as labels and a rewritten body.

## What Changes

- With no verdict in the local log, an issue counts as triaged when GitHub shows one: its body starts with the `<!-- fx:issue v1 ` marker, or it carries an `fx:` phase label, `duplicate` or `wontfix`.
- Such an issue shows no `not triaged` status in `fx issues`, and `fx triage --all` skips it.
- A verdict from GitHub has no logged basis, so it is never reported stale. The log still wins when it has a verdict.
- `fx shape` is unchanged. It still reads only the log, so on a new computer it may triage an `fx: ready` issue again. This is left for a separate issue.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `triage`: an issue with a verdict on GitHub is triaged even without a logged verdict.

## Impact

- `src/issues.rs`: the untriaged test shared by `standing` and `waiting_for_triage`.
- `tests/triage.rs`: a test with a fake `gh` issue carrying the marker body and labels, and an empty log.
- `README.md`: the `fx issues` and `fx triage` sections.
