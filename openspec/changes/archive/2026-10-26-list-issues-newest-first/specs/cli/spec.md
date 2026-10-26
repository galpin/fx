## ADDED Requirements

### Requirement: Open issues are listed newest first

`fx issues`, bare `fx` and the `fx ui` issue lists SHALL order open issues as one flat list by issue number descending, newest first, whatever their standing.

#### Scenario: Mixed standing
- **WHEN** #2 is queued, #5 is not triaged and #9 needs you
- **THEN** `fx issues` lists #9, #5, #2, and the `fx ui` backlog and queue each list their issues in that relative order

## MODIFIED Requirements

### Requirement: List closed issues

`fx issues --closed` SHALL list the repository's closed issues, by issue number descending, newest first, in the same table as the open list, and SHALL NOT list open issues. It SHALL list at most 200 issues, and say so when it hits that limit. A closed issue SHALL show no status text, so it is never marked as needing triage or any other action. Without `--closed`, `fx issues` and bare `fx` SHALL list open issues exactly as before. `fx issues --help` and the command's description SHALL mention the option. `fx triage --all` SHALL consider only open issues.

#### Scenario: Closed issues replace the open list
- **WHEN** #5 is closed and #7 is open, and a person runs `fx issues --closed`
- **THEN** the table lists #5 and not #7

#### Scenario: Most recently closed first
- **WHEN** #3 was closed today and #9 was closed last week
- **THEN** `fx issues --closed` lists #9 before #3, because the higher number comes first

#### Scenario: No action on a closed issue
- **WHEN** a closed issue has no triage verdict
- **THEN** `fx issues --closed` shows it without `not triaged` or any command

#### Scenario: Default list unchanged
- **WHEN** a person runs `fx issues` without `--closed`
- **THEN** only open issues are listed, as before

#### Scenario: Triage all ignores closed issues
- **WHEN** a closed issue has no triage verdict and a person runs `fx triage --all`
- **THEN** that issue is not triaged
