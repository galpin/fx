# triage Specification

## Purpose
TBD - created by archiving change add-triage. Update Purpose after archive.

## Requirements

### Requirement: fx triage

`fx triage <n>` SHALL run the triager on issue #n with its comments and give one verdict: `ready`, `needs info`, `split` or `not planned`, with a kind, a summary, questions, notes for the shaper, and the body in the issue format. It SHALL refuse an issue that has a live change.

#### Scenario: A clear bug
- **WHEN** a person runs `fx triage 12` on a clear bug report
- **THEN** #12 gets `fx: ready`, the `bug` label, its body in the issue format, and a verdict comment

### Requirement: The issue format

factory SHALL own one body format per kind, defined in its `triage-issue` skill, starting with the marker `<!-- fx:issue v1 <kind> -->`. Triage SHALL rewrite every `ready` or `needs info` issue into it, keeping every fact and inventing none, and SHALL keep the reporter's original text unchanged in a collapsed **Original issue** section at the end.

#### Scenario: A second triage
- **WHEN** an issue already in the format is triaged again
- **THEN** its Original issue section is kept as it was and the rest is rewritten

### Requirement: What triage writes

Triage SHALL write to the issue only when its verdict is complete: the body, the kind label, one stage label, and one comment. `split` SHALL comment with the proposed sub-issues; `not planned` SHALL add `duplicate` or `wontfix` and leave the issue open.

#### Scenario: Interrupted
- **WHEN** a person presses Ctrl-C during triage
- **THEN** the issue on GitHub is unchanged

### Requirement: Offer to shape

After a `ready` verdict, in a terminal, `fx triage` SHALL ask `Shape it now? [y]es / [n]o`, and yes SHALL carry on as `fx shape <n>`.

#### Scenario: Shape now
- **WHEN** triage is ready and the person answers `y`
- **THEN** factory shapes the issue in the same command

### Requirement: A stale verdict

A verdict SHALL record its basis: the body after triage's rewrite and the comments of people. When either changes, the verdict SHALL be stale.

#### Scenario: The reporter edits the body
- **WHEN** the reporter edits #12's body after triage
- **THEN** `fx issues` marks #12's verdict as stale

### Requirement: Link to the issue

After any verdict, `fx triage <n>` SHALL print the URL of issue #n as GitHub reports it, before it offers `Shape it now?`.

#### Scenario: A verdict
- **WHEN** `fx triage 9` ends with ready, needs info, split or not planned
- **THEN** the output includes `https://github.com/galpin/factory/issues/9`

#### Scenario: Ready
- **WHEN** triage is ready and offers `Shape it now?`
- **THEN** the link was printed before the prompt
