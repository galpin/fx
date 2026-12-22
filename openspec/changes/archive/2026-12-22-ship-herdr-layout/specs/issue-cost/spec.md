## MODIFIED Requirements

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
