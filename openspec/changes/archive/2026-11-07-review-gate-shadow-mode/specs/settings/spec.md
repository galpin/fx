## MODIFIED Requirements

### Requirement: Limits

`limits.fixes` SHALL be the number of fix steps for a failing check, `limits.lead_steps` the number of lead calls that may run a step, `limits.files` the number of changed files above which a change is at least `merge`, and `limits.lines` the number of changed lines (added plus removed) above which it is. Each SHALL be at least 1, else an error naming the key. The defaults SHALL be `fixes` 2, `lead_steps` 6, `files` 20 and `lines` 600.

#### Scenario: A limit of zero
- **WHEN** a file sets `limits.fixes` to 0
- **THEN** every command fails, naming `limits.fixes`

#### Scenario: A zero file limit
- **WHEN** a file sets `limits.files` to 0
- **THEN** every command fails, naming `limits.files`

#### Scenario: Defaults
- **WHEN** no file sets `limits`
- **THEN** `fx settings` shows `files` 20 and `lines` 600
