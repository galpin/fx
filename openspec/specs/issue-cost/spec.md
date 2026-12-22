# issue-cost Specification

## Purpose
TBD - created by archiving change issue-cost. Update Purpose after archive.

## Requirements

### Requirement: An issue's cost comes from its agents' session records

fx SHALL work out an issue's cost from the session records that Claude Code, Codex and pi keep for sessions run in the issue's worktree, whichever role each had. For each stage, agent and model it SHALL give the tokens in and out and the cost in US dollars. It SHALL count a Claude Code message once however many times the record repeats it.

#### Scenario: A change agent and a reviewer
- **WHEN** an issue's worktree has a Claude Code session from its change agent and a Codex session from its reviewer
- **THEN** the issue's cost has a line for each, with its model and tokens, and the total is their sum

#### Scenario: Another issue's sessions
- **WHEN** sessions exist for another issue's worktree
- **THEN** they are not counted for this issue

#### Scenario: No sessions
- **WHEN** no agent has run in the issue's worktree
- **THEN** the issue has no cost

### Requirement: Dollars come from the agent's own figure, or from a public price list

Where a session record gives its cost in dollars, as pi's does, fx SHALL use that figure. Otherwise fx SHALL price the tokens from LiteLLM's public list of prices per model, pricing cached tokens at their own rates. fx SHALL download the list with `gh`, keep a copy in its home folder, and download it again only when the copy is more than a day old. When a download fails fx SHALL use the copy it has. For a model the list doesn't have, or when fx has no list, fx SHALL give the tokens and no dollars, and SHALL mark the issue's dollar total as incomplete. Usage under Codex's `codex-auto-review` model, which `codex --approve-for-me` runs its guardian subagent on and which is free, SHALL be priced at $0: its tokens count, and it doesn't mark the total incomplete.

#### Scenario: pi session
- **WHEN** a pi session records a cost of $0.05
- **THEN** fx reports $0.05 for it, whatever the list says

#### Scenario: Known model
- **WHEN** a Claude Code session used a model in the list
- **THEN** fx reports its dollars from the list's prices for input, cached input, cache writes and output

#### Scenario: Unknown model
- **WHEN** a session used a model the list doesn't have
- **THEN** its tokens are reported, its dollars are not, and the total shows it is incomplete

#### Scenario: Fresh copy
- **WHEN** fx's copy of the list is less than a day old
- **THEN** fx prices from the copy without downloading

#### Scenario: Offline with no copy
- **WHEN** the list can't be downloaded and fx has no copy
- **THEN** Claude Code and Codex sessions show tokens and no dollars, and pi sessions still show their own dollars

#### Scenario: Codex's guardian
- **WHEN** a Codex agent ran with `--approve-for-me` and its guardian subagent's session in the worktree used `codex-auto-review`
- **THEN** that session's tokens are reported at $0, and the total is complete if every other model has a price

### Requirement: fx:issues shows each open issue's cost

`fx:issues` SHALL show a `COST` column with the dollars and total tokens of each open issue that has a worktree, and nothing for other issues. Without `jq` the column SHALL be empty.

#### Scenario: Issue in progress
- **WHEN** an open issue's sessions total $4.12 and 1.3 million tokens
- **THEN** its row shows `$4.12 1.3M` under `COST`

#### Scenario: Issue not started
- **WHEN** an open issue has no worktree
- **THEN** its `COST` is empty

### Requirement: Cost is split by stage

fx SHALL put each session's usage in a stage: Proposal, Build or Review. fx SHALL end the first prompt of each agent it starts with a marker naming its role, `<!-- fx:agent role=change -->` or `<!-- fx:agent role=review -->`. A session whose first prompt has the reviewer's marker SHALL be Review. Any other session's usage SHALL be Proposal when it came before the person approved the proposal, which is when the issue was first labelled `building` after being labelled `proposed`, and Build otherwise. When the issue has no such approval, all usage that isn't Review SHALL be Build.

#### Scenario: A change with a proposal
- **WHEN** the change agent used 3M tokens before the issue was labelled `building` after `proposed`, and 15M after
- **THEN** Proposal has the 3M and Build the 15M

#### Scenario: A change with no proposal
- **WHEN** the issue was never labelled `proposed`
- **THEN** the change agent's usage is all Build, and there is no Proposal

#### Scenario: Reviewer
- **WHEN** fx started a session as the issue's reviewer
- **THEN** its usage is Review, whenever it ran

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

### Requirement: fx:costs shows what every merged change cost on one page

`fx:costs` SHALL write an HTML page to `<FX_HOME>/<owner>__<repo>/costs.html` and open it in the browser, or print its path when no browser can be opened. The page SHALL be a table with a row for each closed issue labelled `merged` that has a cost comment, newest first: the day it closed, its number and title linked to the issue, its dollars for Proposal, Build and Review, each followed in brackets by the models that stage used, each once, in alphabetical order and separated by commas, and its total. A last row SHALL give the totals, in dollars only. The page SHALL take every figure and model from the JSON in the cost comments' markers. It SHALL read only cost comments written by someone with write access to the repository, taking the latest, and SHALL ignore one whose figures are not numbers. A stage with a model fx has no price for SHALL show as incomplete, as SHALL every total that includes it. Without `jq`, `fx:costs` SHALL stop and say `jq` is needed.

#### Scenario: Two merged changes
- **WHEN** two merged issues have cost comments totalling $4.12 and $1.50
- **THEN** the page has a row for each, linked to its issue, and a last row with a total of $5.62

#### Scenario: A change with no proposal
- **WHEN** a merged issue's cost comment has no Proposal entry
- **THEN** its Proposal cell is empty

#### Scenario: The models a change used
- **WHEN** a merged issue's cost comment has Build entries for `gpt-6.2-sol` at $1.00, `claude-fable-5-2` at $2.00 and `claude-fable-5-2` again at $0.50, and a Review entry for `claude-opus-5-5` at $0.25
- **THEN** its Build cell is `$3.50 (claude-fable-5-2, gpt-6.2-sol)` and its Review cell is `$0.25 (claude-opus-5-5)`

#### Scenario: The totals row
- **WHEN** the page has a row for any merged issue
- **THEN** the totals row's cells give dollars and name no models

#### Scenario: Other issues
- **WHEN** an issue is open, or closed without the `merged` label
- **THEN** it has no row

#### Scenario: A stranger's comment
- **WHEN** someone without write access comments on a merged issue with a cost marker of their own
- **THEN** the page shows the figures from fx's comment, not theirs

#### Scenario: A title with HTML in it
- **WHEN** a merged issue's title is `Escape <b> in titles`
- **THEN** the page shows the title as written, not bold

#### Scenario: A model name with HTML in it
- **WHEN** a merged issue's cost comment names the model `<b>`
- **THEN** the page shows the name as written, not bold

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

### Requirement: fx:costs writes the figures as JSON for programs

Whenever fx writes `costs.html`, it SHALL also write `costs.json` beside it, with `version` (`1`, raised when a reader would misread the new shape), `updated_at` (when it was written, in UTC), `fx` (the path of the `fx.sh` that wrote it), `repository` (`owner/repo`) and `issues`: one entry for each row of the page, in the same order, with `issue`, `title`, `merged_at`, `proposal`, `build`, `review` and `total` in US dollars rounded to the cent, and `unpriced`. A stage's dollars SHALL be the sum of its priced entries, and `0` when it has none. `unpriced` SHALL be `true` when any entry of the issue's cost comment has no price. fx SHALL replace the file whole, so a reader never sees it half written.

#### Scenario: The page's rows
- **WHEN** `fx:costs` writes a page with rows for two merged issues
- **THEN** `costs.json` has `"version":1` and an entry for each, with the same dollars for each stage and in total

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
