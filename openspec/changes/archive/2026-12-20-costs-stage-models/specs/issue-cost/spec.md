## MODIFIED Requirements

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
