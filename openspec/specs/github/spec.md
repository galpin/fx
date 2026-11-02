# github Specification

## Purpose
TBD - created by archiving change add-foundation. Update Purpose after archive.

## Requirements

### Requirement: GitHub through gh, with no cache

factory SHALL read and write GitHub only by running `gh`, and SHALL keep no cache: every read SHALL call `gh`.

#### Scenario: A label changed on GitHub
- **WHEN** a person removes `fx: ready` from an issue on GitHub
- **THEN** the next `fx issues` shows the issue without that stage

### Requirement: One stage label

An issue SHALL carry at most one `fx:` stage label. Setting a stage SHALL remove every other stage label in the same `gh` call. `fx: needs you` SHALL be separate from the stage and SHALL be added or removed on its own.

#### Scenario: Moving from proposing to proposed
- **WHEN** factory sets #12's stage to `proposed`
- **THEN** #12 carries `fx: proposed` and no other `fx:` stage label

### Requirement: fx issues

`fx issues` SHALL list the repository's open issues with number, kind, stage, title and cost so far, and mark those that need the person and those whose change is stopped. It SHALL list what needs the person first, then changes in flight, then the queue, then the rest. It SHALL write nothing.

#### Scenario: Ordering
- **WHEN** #18 is `proposed` with `fx: needs you`, #15 is `building`, and #21 is `queued`
- **THEN** `fx issues` lists #18, then #15, then #21

### Requirement: Close an issue as not planned

Factory SHALL close a removed issue with `gh issue close --reason "not planned"` and SHALL NOT delete it.

#### Scenario: Closed, not deleted
- **WHEN** an issue is removed
- **THEN** it remains on GitHub in the closed state

### Requirement: gh api on Enterprise hosts

When the repository is on a host other than github.com, every `gh api` call SHALL pass `--hostname HOST` and a path of `repos/OWNER/REPO/...`, and SHALL NOT put the host in the path. For github.com it SHALL pass no `--hostname`.

#### Scenario: Sub-issues on GitHub Enterprise
- **WHEN** the repository is `rbtg.ghe.com/rbt/rbot` and factory reads the sub-issues of #28
- **THEN** it runs `gh api --hostname rbtg.ghe.com repos/rbt/rbot/issues/28/sub_issues?per_page=100`

#### Scenario: Sub-issues on github.com
- **WHEN** the repository is `rbt/rbot`
- **THEN** it runs `gh api repos/rbt/rbot/issues/28/sub_issues?per_page=100` with no `--hostname`
