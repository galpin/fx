## MODIFIED Requirements

### Requirement: The cost is recorded on the issue at merge

After merging an issue's change, `fx:merge` SHALL post one comment on the issue with a row for each stage, agent and model (tokens in, tokens out, dollars) and the total, saying the dollars are at API prices. The comment SHALL also carry the exact figures for a script to read, as a JSON array inside its `<!-- fx:cost … -->` marker, with an entry for each row: `stage`, `agent`, `model`, `in`, `out` and `usd`, where `usd` is `null` for a model fx has no price for. When there is no cost, or it can't be worked out or posted, the merge SHALL still complete, and fx SHALL say the cost wasn't recorded.

#### Scenario: Merge
- **WHEN** the person merges a change whose worktree has sessions
- **THEN** the issue gets a comment with the cost of each stage, by agent and model, and the total

#### Scenario: Exact figures
- **WHEN** a merged change's Build used 1,310,400 tokens in, which the table shows as `1.3M`
- **THEN** the comment's marker holds an entry with `"stage":"Build"` and `"in":1310400`

#### Scenario: No jq
- **WHEN** the person merges and `jq` isn't installed
- **THEN** the change merges, and fx says the cost wasn't recorded because `jq` is missing

## ADDED Requirements

### Requirement: fx:costs shows what every merged change cost on one page

`fx:costs` SHALL write an HTML page to `<FX_HOME>/<owner>__<repo>/costs.html` and open it in the browser, or print its path when no browser can be opened. The page SHALL be a table with a row for each closed issue labelled `merged` that has a cost comment, newest first: the day it closed, its number and title linked to the issue, its dollars for Proposal, Build and Review, and its total. A last row SHALL give the totals. The page SHALL take every figure from the JSON in the cost comments' markers. It SHALL read only cost comments written by someone with write access to the repository, taking the latest, and SHALL ignore one whose figures are not numbers. A stage with a model fx has no price for SHALL show as incomplete, as SHALL every total that includes it. Without `jq`, `fx:costs` SHALL stop and say `jq` is needed.

#### Scenario: Two merged changes
- **WHEN** two merged issues have cost comments totalling $4.12 and $1.50
- **THEN** the page has a row for each, linked to its issue, and a last row with a total of $5.62

#### Scenario: A change with no proposal
- **WHEN** a merged issue's cost comment has no Proposal entry
- **THEN** its Proposal cell is empty

#### Scenario: Other issues
- **WHEN** an issue is open, or closed without the `merged` label
- **THEN** it has no row

#### Scenario: A stranger's comment
- **WHEN** someone without write access comments on a merged issue with a cost marker of their own
- **THEN** the page shows the figures from fx's comment, not theirs

#### Scenario: A title with HTML in it
- **WHEN** a merged issue's title is `Escape <b> in titles`
- **THEN** the page shows the title as written, not bold

### Requirement: fx:costs records the cost of merged issues that have none

Before writing the page, `fx:costs` SHALL post the cost comment on each closed issue labelled `merged` that has none and whose agents' session records are still on disk, and SHALL include it on the page. It SHALL leave an issue with neither a comment nor records off the page, and SHALL say how many it left off.

#### Scenario: Records still on disk
- **WHEN** a merged issue has no cost comment and its worktree's sessions are still on disk
- **THEN** `fx:costs` posts the cost comment on it and the page has its row

#### Scenario: Run twice
- **WHEN** `fx:costs` runs again
- **THEN** it posts no second comment

#### Scenario: No records
- **WHEN** a merged issue has no cost comment and no session records
- **THEN** it has no row, and `fx:costs` says one merged issue has no cost recorded
