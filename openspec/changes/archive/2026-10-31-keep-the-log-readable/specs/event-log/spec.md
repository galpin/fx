## ADDED Requirements

### Requirement: The log stays readable across versions

`events.jsonl` and `costs.jsonl` SHALL be read back by every later `fx` build. A change SHALL NOT remove or retype a field, variant or event type that has been written; old values SHALL be mapped when read. Report types the log stores SHALL ignore unknown fields. A logged verdict whose state is `split` SHALL read as `explore`, and its `sub_issues` SHALL be ignored.

#### Scenario: A verdict from before explore
- **WHEN** the log holds a `triaged` event whose verdict has `"sub_issues":[]`, or the state `split`
- **THEN** `fx show` and `fx costs` read the whole log
- **AND** the `split` verdict reads as state `explore`

### Requirement: A fixture of every shape written

`tests/fixtures/events.jsonl` and `tests/fixtures/costs.jsonl` SHALL hold one line for each event type and field set `fx` has written, oldest first, and a test SHALL read every line of both through `Log` and fail on any error. Lines SHALL only be appended: a change that writes a new shape adds a line, and never edits or removes one. Each file SHALL say so in a comment at its top, and `AGENTS.md` SHALL carry the rule.

#### Scenario: A shape is no longer readable
- **WHEN** a change makes a fixture line fail to read
- **THEN** the test fails
