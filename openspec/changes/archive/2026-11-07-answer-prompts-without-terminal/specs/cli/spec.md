## ADDED Requirements

### Requirement: Agents answer prompts with flags

`fx go --approve`, `fx merge --yes` and `fx drop --yes` SHALL answer yes to `Approve?`, `Merge?` and the drop confirmation respectively, with stdin not a terminal and without a pseudo-terminal. Each flag SHALL answer only its own prompt. Without a terminal and without the flag, the command SHALL print how to answer, naming the flag, exit `0` and hold no lock.

#### Scenario: Answer without a terminal
- **WHEN** an agent runs `fx merge 12 --yes </dev/null` and #12 is ready to merge
- **THEN** fx lands the change and exits

#### Scenario: Hint without the flag
- **WHEN** `fx merge 12` runs with stdin not a terminal and #12 is ready to merge
- **THEN** fx prints that `fx merge 12 --yes` lands it, exits `0` and holds no lock

### Requirement: Go --approve applies to every issue

`--approve` SHALL apply to every issue listed on `fx go`, and SHALL NOT be combined with `--skip-approval` or `--yolo`.

#### Scenario: Conflict
- **WHEN** a person runs `fx go 12 --approve --skip-approval`
- **THEN** fx refuses the combination and exits non-zero

### Requirement: Issues as JSON

`fx issues --json`, with or without `--closed`, SHALL print one JSON array on stdout, in the table's order, and nothing else. Each element SHALL have `number`, `title`, `kind` (string or `null`), `phase` (string or `null`), `needs_you` (boolean), `cost` (US dollars, `0` when none) and `pull_request` (URL or `null`). It SHALL hold no escape codes.

#### Scenario: Open issues
- **WHEN** #12 waits for approval and has spent $0.40, and an agent runs `fx issues --json`
- **THEN** the array holds an element with `number` 12, `phase` `proposed`, `needs_you` true and `cost` 0.4

### Requirement: Show an issue as JSON

`fx show <issue> --json` SHALL print one JSON object on stdout with the fields of `fx issues --json` plus `body` and `comments`, each comment `{author, created_at, body}` in order. A missing issue SHALL still say so on stderr and exit `1`.

#### Scenario: Comments
- **WHEN** #12 has two comments and an agent runs `fx show 12 --json`
- **THEN** `comments` holds both in order
