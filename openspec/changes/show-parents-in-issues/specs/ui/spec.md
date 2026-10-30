## ADDED Requirements

### Requirement: Parents in the issues route

For each open issue labelled `fx: parent`, `GET /api/issues` SHALL fetch its sub-issues once and add to its row `parent`: its `subIssues` (number, title, `state` of `merged`, `running`, `queued` or `waiting`, and `phase`), its `later` lines, its `outline` (`outcome`, `decided`), its `status` text as `fx` words it, and `usd`, the cost ledger's sum for the parent and each listed sub-issue. Closed merged sub-issues SHALL stay in `subIssues`; one closed without merging SHALL NOT. A parent whose body does not parse SHALL still be listed, with an empty outline and no Later lines. Every open issue that is a sub-issue of a listed parent SHALL carry `partOf`, the parent's number. Other issues SHALL cost no extra `gh` call.

#### Scenario: A parent with sub-issues
- **WHEN** #140 is `fx: parent` with sub-issues #141 (merged), #142 (live) and #143 (queued), and two Later lines
- **THEN** its row has `parent.status` "1 merged · 1 running · 1 queued · 2 later", `usd` summing the ledger for #140 to #143, and #142 and #143 carry `"partOf": 140`

#### Scenario: A sub-issue dropped
- **WHEN** a sub-issue of #140 is closed without a merge
- **THEN** it is absent from `parent.subIssues`

### Requirement: Parents in the Issues view

The backlog SHALL show a sub-issue of a listed parent under that parent, not at the top level. A parent row SHALL show a disclosure triangle, its number, title and `merged/total`; each sub-issue row a state mark (✓ merged, ● running in the working colour, ○ otherwise), then "N later" as a muted row. The reader of a parent SHALL show a `parent` chip beside the kind chip, a bar with one segment per sub-issue and Later line, the status line with "$N.NN so far", the outline's Outcome and Decided as cards, the sub-issues with their stage, and the Later lines. Its one action SHALL be Explore, disabled with the title "Coming soon". Running and Queue rows of a sub-issue SHALL show "part of #N" in muted text. Nothing about a parent SHALL appear under Needs you, and the floor SHALL be unchanged.

#### Scenario: Nested backlog
- **WHEN** #141 is a sub-issue of listed parent #140
- **THEN** #141 appears under #140, and #140 shows `1/5`

#### Scenario: Running row
- **WHEN** #142, a sub-issue of #140, is running
- **THEN** its Running row reads "part of #140"
