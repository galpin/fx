## MODIFIED Requirements

### Requirement: fx triage

`fx triage <n>...` SHALL take one or more issue numbers. For each issue, in the order given and each number once, it SHALL run the triager on issue #n with its comments and give one verdict: `ready`, `needs info`, `explore` or `not planned`, with a kind, a summary, questions, notes for the proposer, and the body in the issue format. It SHALL refuse an issue that has a live change. When an issue fails, it SHALL report the error, carry on with the remaining issues, and exit non-zero.

#### Scenario: Explore
- **WHEN** the triager gives the verdict `explore` with a reason
- **THEN** the issue is labelled `fx: parent` and not `fx: needs you`, and the comment reads "**This issue is too big for one change.** {reason} Explore it in `fx ui` to break it down."

#### Scenario: Explore without a reason
- **WHEN** the triager gives `explore` with a blank `reason`
- **THEN** the report is rejected as invalid

#### Scenario: A clear bug
- **WHEN** a person runs `fx triage 12` on a clear bug report
- **THEN** #12 gets `fx: ready`, the `bug` label, its body in the issue format, and a verdict comment

#### Scenario: Several issues
- **WHEN** a person runs `fx triage 1 2 3`
- **THEN** #1, #2 and #3 each get the verdict, labels, body rewrite and comment that `fx triage <n>` gives

#### Scenario: One issue fails
- **WHEN** a person runs `fx triage 1 2` and #1 has a live change
- **THEN** factory reports the error for #1, still triages #2, and exits non-zero

#### Scenario: A repeated number
- **WHEN** a person runs `fx triage 1 1`
- **THEN** #1 is triaged once

### Requirement: What triage writes

Triage SHALL write to the issue only when its verdict is complete: the body, the title when the verdict carries a new one, the kind label, one stage label, and one comment. A verdict SHALL carry a new title only when the reporter's is unclear, misleading or too vague. The new title SHALL say in plain words what the issue is about and SHALL NOT guess a cause. A verdict without a title SHALL leave the title unchanged, and a title that is empty SHALL be rejected as an invalid report. `explore` SHALL label the issue `fx: parent` and comment with the reason and a pointer to Explore in `fx ui`; `not planned` SHALL add `duplicate` or `wontfix` and leave the issue open.

#### Scenario: Interrupted
- **WHEN** a person presses Ctrl-C during triage
- **THEN** the issue on GitHub is unchanged, its title included

#### Scenario: A verdict with a title
- **WHEN** the verdict carries a new title
- **THEN** the issue's title is set to it along with the body

#### Scenario: A verdict without a title
- **WHEN** the verdict carries no title
- **THEN** the issue's title is unchanged

#### Scenario: An empty title
- **WHEN** the report carries a blank title
- **THEN** the report is rejected and nothing is written to the issue

### Requirement: Link to the issue

After any verdict, `fx triage` SHALL print the URL of each issue it triaged as GitHub reports it, before it offers `Start it now?`.

#### Scenario: A verdict
- **WHEN** `fx triage 9` ends with ready, needs info, explore or not planned
- **THEN** the output includes `https://github.com/galpin/factory/issues/9`

#### Scenario: Ready
- **WHEN** triage is ready and offers `Start it now?`
- **THEN** the link was printed before the prompt
