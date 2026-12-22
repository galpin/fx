## ADDED Requirements

### Requirement: fx:costs writes the figures as JSON for programs

Whenever fx writes `costs.html`, it SHALL also write `costs.json` beside it, with `updated_at` (when it was written, in UTC), `fx` (the path of the `fx.sh` that wrote it), `repository` (`owner/repo`) and `issues`: one entry for each row of the page, in the same order, with `issue`, `title`, `merged_at`, `proposal`, `build`, `review` and `total` in US dollars rounded to the cent, and `unpriced`. A stage's dollars SHALL be the sum of its priced entries, and `0` when it has none. `unpriced` SHALL be `true` when any entry of the issue's cost comment has no price. fx SHALL replace the file whole, so a reader never sees it half written.

#### Scenario: The page's rows
- **WHEN** `fx:costs` writes a page with rows for two merged issues
- **THEN** `costs.json` has an entry for each, with the same dollars for each stage and in total

#### Scenario: An unpriced model
- **WHEN** a merged issue's Build used a model fx has no price for, and a priced one at $1.00
- **THEN** its entry has `"build":1` and `"unpriced":true`

#### Scenario: A change with no proposal
- **WHEN** a merged issue's cost comment has no Proposal entry
- **THEN** its entry has `"proposal":0`

### Requirement: fx:merge rewrites the cost files

After recording the cost of the issue it merged, `fx:merge` SHALL write `costs.html` and `costs.json` again from the merged issues on GitHub, without opening the browser. When they can't be written, the merge SHALL still complete.

#### Scenario: Merge
- **WHEN** the person merges an issue's change and its cost is recorded
- **THEN** `costs.json` has an entry for that issue

#### Scenario: GitHub can't list the issues
- **WHEN** listing the merged issues fails after the merge
- **THEN** the merge still completes

### Requirement: fx costs --live prints the cost of work in progress

`fx costs --live` SHALL print a JSON array with an entry for each issue that has a worktree with session records: `issue`, `usd` (the sum of its priced usage, rounded to the cent), `tokens` and `unpriced`. It SHALL call nothing on GitHub but the price list's daily refresh, and SHALL write and open nothing. Without `jq` it SHALL print `[]`.

#### Scenario: An issue in progress
- **WHEN** an issue's worktree has sessions totalling $4.12 and 1.3 million tokens
- **THEN** `fx costs --live` prints an entry with `"issue"`, `"usd":4.12` and `"tokens":1300000`

#### Scenario: No sessions yet
- **WHEN** an issue's worktree has no sessions
- **THEN** it has no entry
