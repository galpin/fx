# triage Specification

## Purpose
TBD - created by archiving change add-triage. Update Purpose after archive.

## Requirements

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

### Requirement: The issue format

factory SHALL own one body format per kind, defined in its `triage-issue` skill, starting with the marker `<!-- fx:issue v1 <kind> -->`. Triage SHALL rewrite every `ready` or `needs info` issue into it, keeping every fact and inventing none, and SHALL keep the reporter's original text unchanged in a collapsed **Original issue** section at the end. When triage replaces the title, that section SHALL also hold the reporter's title.

#### Scenario: A second triage
- **WHEN** an issue already in the format is triaged again
- **THEN** its Original issue section is kept as it was and the rest is rewritten

#### Scenario: A retitled issue
- **WHEN** triage replaces the title "it breaks" with a clearer one
- **THEN** the Original issue section holds "it breaks" as the reporter's title

#### Scenario: Retitled twice
- **WHEN** an issue whose Original issue section already holds a title is retitled again
- **THEN** the section still holds the first title only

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

### Requirement: Offer to propose

After a `ready` verdict, in a terminal, `fx triage` SHALL ask `Start it now? [y]es / [n]o` only when one issue number was given, and yes SHALL carry on as `fx go <n>`. With several issue numbers, or with `--all`, it SHALL NOT ask. The `ready` comment SHALL say the issue is ready to propose.

#### Scenario: Propose now
- **WHEN** triage is ready and the person answers `y`
- **THEN** factory starts the issue's change in the same command

#### Scenario: Several issues
- **WHEN** a person runs `fx triage 1 2` and both are ready
- **THEN** factory does not ask `Start it now?`

#### Scenario: All, one match
- **WHEN** a person runs `fx triage --all` and the one issue it triages is ready
- **THEN** factory does not ask `Start it now?`

### Requirement: Triage every untriaged issue

`fx triage --all` SHALL triage every open issue that `fx issues` shows as `not triaged`, in descending issue number, newest first, each exactly as `fx triage <n>` would. It SHALL leave alone every other issue: one with a verdict, stale or not, one with a live change, one queued and one marked needs-you. It SHALL print how many issues it will triage before the first. When there are none, it SHALL say so and exit successfully. When an issue fails, it SHALL report the error, carry on and exit non-zero. `--all` SHALL NOT be combined with issue numbers, and `fx triage` with neither SHALL fail with a usage error.

#### Scenario: A backlog
- **WHEN** #1 and #3 are untriaged, #2 has a verdict and #4 has a live change, and a person runs `fx triage --all`
- **THEN** #3 is triaged before #1, each gets the verdict, labels, body rewrite, comment and link that `fx triage <n>` gives, and #2 and #4 are unchanged

#### Scenario: A stale verdict
- **WHEN** #5's verdict is stale and a person runs `fx triage --all`
- **THEN** #5 is not triaged

#### Scenario: Nothing to triage
- **WHEN** every open issue has a verdict or a change and a person runs `fx triage --all`
- **THEN** factory says there is nothing to triage and exits successfully

#### Scenario: Numbers with --all
- **WHEN** a person runs `fx triage --all 12`
- **THEN** factory fails with a usage error and triages nothing

#### Scenario: Neither
- **WHEN** a person runs `fx triage`
- **THEN** factory fails with a usage error that names `--all` and issue numbers

### Requirement: A stale verdict

A verdict SHALL record its basis: the body after triage's rewrite and the comments of people. When either changes, the verdict SHALL be stale. A change of title SHALL NOT make it stale.

#### Scenario: The reporter edits the body
- **WHEN** the reporter edits #12's body after triage
- **THEN** `fx issues` marks #12's verdict as stale

#### Scenario: Triage retitles
- **WHEN** triage replaces #12's title
- **THEN** `fx issues` does not mark #12's verdict as stale

### Requirement: Link to the issue

After any verdict, `fx triage` SHALL print the URL of each issue it triaged as GitHub reports it, before it offers `Start it now?`.

#### Scenario: A verdict
- **WHEN** `fx triage 9` ends with ready, needs info, explore or not planned
- **THEN** the output includes `https://github.com/galpin/factory/issues/9`

#### Scenario: Ready
- **WHEN** triage is ready and offers `Start it now?`
- **THEN** the link was printed before the prompt

### Requirement: A verdict read from GitHub

When the local log holds no verdict for an issue, factory SHALL treat the issue as triaged if GitHub shows one: the body starts with the `fx:issue` marker, or the issue carries an `fx:` phase label, `duplicate` or `wontfix`. `fx issues` SHALL NOT show such an issue as `not triaged`, and `fx triage --all` SHALL leave it alone. Such a verdict has no recorded basis, so factory SHALL NOT mark it stale. A verdict in the log SHALL take precedence.

#### Scenario: A second computer
- **WHEN** #12 was triaged ready on another computer, so it has the marker body and `fx: ready`, and the log here is empty
- **THEN** `fx issues` does not show #12 as `not triaged`, and `fx triage --all` does not triage it

#### Scenario: Not planned
- **WHEN** an issue with no log carries `wontfix` and no marker body
- **THEN** `fx issues` does not show it as `not triaged`

#### Scenario: Never triaged
- **WHEN** an issue has no marker body, no `fx:` phase label, no `duplicate` or `wontfix`, and no log
- **THEN** `fx issues` shows it as `not triaged`

#### Scenario: Edited after triage elsewhere
- **WHEN** the reporter edits the body of such an issue with no log
- **THEN** `fx issues` shows no status for it, because there is no basis to compare

### Requirement: Answer needs info questions

After a `needs info` verdict with questions, in a terminal, `fx triage` SHALL ask each question in turn only when one issue number was given. A question with options SHALL show them numbered, mark the recommended one, and take a number; a question without options SHALL take one line of text. Every prompt SHALL offer **later**, which stops asking, posts nothing, and leaves the verdict and labels as triage set them. When every question is answered, fx SHALL post the answers as one comment naming each question with its answer, without the factory signature so triage counts it as the person's words, and SHALL triage the issue again and show the new verdict. A new `needs info` verdict SHALL ask again. With several issue numbers, with `--all`, or without a terminal, it SHALL NOT ask.

#### Scenario: Answer by choosing
- **WHEN** triage is needs info with a question offering options and the person picks one, and answers the rest
- **THEN** fx posts one comment with each question and its answer, then triages the issue again without another command

#### Scenario: An open question
- **WHEN** a question has no options
- **THEN** fx takes one typed line as its answer

#### Scenario: Later
- **WHEN** the person chooses later at any prompt
- **THEN** fx posts nothing and the issue stays needs info

#### Scenario: No terminal
- **WHEN** `fx triage 12` is piped and the verdict is needs info
- **THEN** fx prints the verdict, asks nothing, and exits `0`

### Requirement: Answers comment is shared

The comment that answers a needs-info verdict's questions SHALL be built in one place, naming each question with its answer under an **Answers** heading and carrying no factory signature, and both the terminal flow and the UI SHALL use it.

#### Scenario: Two questions answered
- **WHEN** the questions "Which store?" and "Keep old data?" are answered "SQLite" and "yes"
- **THEN** the comment lists `1. Which store?` with `> SQLite` and `2. Keep old data?` with `> yes`

### Requirement: fx go answers needs info questions

When `fx go <n>` triages an issue and the verdict is `needs info` with questions, in a terminal, it SHALL ask them exactly as `fx triage` does, only when one issue number was given. When every question is answered it SHALL post the answers as one comment, triage the issue again, and, if the verdict is now `ready`, carry on with the change in the same command. A new `needs info` verdict SHALL ask again. Choosing **later** SHALL end the command with the verdict as triage set it. With several issue numbers, under `FACTORY_YES`, or without a terminal, it SHALL NOT ask.

#### Scenario: Answers make the issue ready
- **WHEN** `fx go 12` finds the issue needs info and the person answers every question, and triage is then ready
- **THEN** fx posts one unsigned comment, and starts the change without a second `fx go`

#### Scenario: Later
- **WHEN** the person chooses later at any prompt of `fx go 12`
- **THEN** fx posts nothing, starts no change, and the issue stays needs info

#### Scenario: Unattended
- **WHEN** `fx go 12` finds needs info without a terminal, under `FACTORY_YES`, or `fx go 12 13` does
- **THEN** fx asks nothing and stops as before

### Requirement: A null reason is a missing reason
Triage SHALL read a verdict whose `reason` is null as having an empty reason, the same as a verdict without a `reason`. The triager's role SHALL show `reason` as `"<...>" | null`.

#### Scenario: Null reason on a ready verdict
- **WHEN** the triager gives a `ready` verdict with `"reason": null`
- **THEN** the report parses and the verdict is valid

#### Scenario: Null reason on explore
- **WHEN** the triager gives `explore` with `"reason": null`
- **THEN** the verdict is rejected like an `explore` without a reason

### Requirement: Triage decides spec and human

A `ready` or `needs info` verdict SHALL carry `spec`, `human` and a non-blank reason for each (`spec_reason`, `human_reason`), as defined by the `review-required` skill. A verdict that lacks any of them SHALL be rejected as an invalid report. A verdict logged before this requirement, without them, SHALL still load. Triage SHALL apply no floors, as it has no diff.

#### Scenario: A decision in the verdict
- **WHEN** the triager reports `ready` with `spec` `no`, `human` `none` and a reason for each
- **THEN** the logged `triaged` event holds all four

#### Scenario: A missing reason
- **WHEN** the report has `human` and a blank `human_reason`
- **THEN** the report is rejected

#### Scenario: An old verdict
- **WHEN** the log holds a `triaged` event with no decision
- **THEN** it loads and its issue has no current decision
