# issue-attachments Specification

## Purpose
TBD - created by archiving change see-issue-attachments. Update Purpose after archive.

## Requirements

### Requirement: Agents see an issue's attachments

Triage, the change agent and the reviewer SHALL download each file attached to the issue, such as a screenshot linked as `https://github.com/user-attachments/assets/<id>`, with `gh api <link> > <file>` into a temporary folder, and open it. Triage SHALL say it can't read an attachment only when the download fails or the file can't be opened, and SHALL never guess what it shows.

#### Scenario: Screenshot in a private repository
- **WHEN** an issue in a private repository links a screenshot that returns 404 without auth
- **THEN** the agent downloads it with `gh api`, opens it, and uses what it shows

#### Scenario: Attachment that can't be downloaded
- **WHEN** `gh api` fails for an attachment's link
- **THEN** triage says it couldn't read that attachment, and doesn't guess what it shows
