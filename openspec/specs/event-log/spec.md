# event-log Specification

## Purpose
TBD - created by archiving change add-foundation. Update Purpose after archive.

## Requirements

### Requirement: One event log

factory SHALL append every event to `~/.factory/events.jsonl`, one JSON object per line, for every project. Each event SHALL carry its time, its project as `owner/name`, its issue number, and its type. Events SHALL never be edited or removed.

#### Scenario: Two projects
- **WHEN** factory triages an issue in two repositories
- **THEN** both events are lines in the same file, each naming its project

### Requirement: The log is the source of truth

All of factory's state about a change SHALL be a fold of the events that name its project and issue. There SHALL be no other store of state.

#### Scenario: Resuming in another process
- **WHEN** one `fx` process stops and another starts on the same change
- **THEN** the second sees everything the first recorded

### Requirement: Safe appends

Each append SHALL write one whole line while holding an exclusive lock on the file, so several `fx` processes can append at once.

#### Scenario: Parallel appends
- **WHEN** two processes append at the same time
- **THEN** every line in the file is a whole event

### Requirement: The cost ledger

Every attempt's cost SHALL also be appended, as a flat line, to `~/.factory/costs.jsonl`: time, project, issue, attempt, stage, role, agent, model, tier, US dollars, seconds, outcome and the fx build. The fx build SHALL be the commit `fx` was built from, as a short SHA with `-dirty` appended when the tree had uncommitted changes, or the package version when built without git. The same fx build SHALL be recorded on the attempt's `attempt_ended` event. When the agent reports them, the line SHALL also hold `tokens`, the input, output, cache read and cache write tokens summed over every turn of the attempt, and `model_id`, the exact model the agent ran, next to `model`, the alias asked for. When the agent reports no usage the line SHALL have no `tokens` field, and SHALL NOT hold zeros in its place. When it reports no exact model the line SHALL have no `model_id`. The matching `AttemptEnded` event SHALL hold the same `tokens` and `model_id`. When a proposal is recorded and its estimate is a range, factory SHALL also append one estimate line: time, project, issue and an `estimate` object with `low` and `high`, in US dollars. An estimate line SHALL NOT count as spending: per-issue cost, totals and the estimate calculation SHALL ignore it. The ledger SHALL be append-only and SHALL be rebuildable from the event log.

#### Scenario: An attempt ends
- **WHEN** a bot's attempt ends
- **THEN** one line with its cost and the fx build is appended to the ledger
- **AND** the attempt's `attempt_ended` event carries the same fx build

#### Scenario: Built without git
- **WHEN** `fx` is built from a source tree with no `.git`
- **THEN** its fx build is the package version

#### Scenario: An agent reports usage
- **WHEN** an attempt ends and its agent reported usage
- **THEN** the ledger line and the `AttemptEnded` event both hold `tokens` with input, output, cache read and cache write

#### Scenario: An attempt has several turns
- **WHEN** an attempt takes two turns and the agent reports usage for each
- **THEN** each count in `tokens` is the sum over both turns

#### Scenario: An agent reports no usage
- **WHEN** an attempt ends and its agent reported no usage
- **THEN** neither the ledger line nor the event has a `tokens` field

#### Scenario: The agent reports its model
- **WHEN** an attempt ends and the agent named the model it ran
- **THEN** the line and the event hold that name as `model_id` and keep the requested alias as `model`

#### Scenario: A proposal with an estimate
- **WHEN** a proposal is recorded in a project with five or more merged changes
- **THEN** one estimate line with the low and high figures is appended to the ledger, and the `proposed` event holds the same range

#### Scenario: A proposal without an estimate
- **WHEN** a proposal is recorded in a project with fewer than five merged changes
- **THEN** no line is appended to the ledger

#### Scenario: Totals ignore the estimate
- **WHEN** the ledger holds attempt lines and an estimate line for an issue
- **THEN** that issue's cost, the spent total and the next estimate equal what they would be without the estimate line

#### Scenario: A revised proposal
- **WHEN** a person asks for a revision and the change is proposed again
- **THEN** a second estimate line is appended and the first stays

### Requirement: Lines written before the rename still load

Reading the logs SHALL accept the event type `shaped`, the stage `shape` and the role `shaper` in lines already written, as `proposed`, `propose` and `proposer`. New lines SHALL use the new names. Settings SHALL NOT accept `shaper`.

#### Scenario: An old log
- **WHEN** `events.jsonl` holds a `shaped` event and an attempt with stage `shape` and role `shaper`, and `costs.jsonl` holds the same stage and role
- **THEN** the change loads as proposed, and no command fails on those lines

### Requirement: The proposed event records the estimate

The `proposed` event SHALL record the estimate shown at proposing. A range SHALL hold `low`, `high` and the method that made it. When there is no estimate yet, the event SHALL record that explicitly, with the method. A `proposed` or `shaped` event without the field SHALL still load, and SHALL be read as having no estimate recorded, not as having no estimate yet. A range SHALL also be written to the cost ledger as an estimate line; no estimate yet SHALL write none.

#### Scenario: An estimate
- **WHEN** a project has five or more merged changes and a change is proposed
- **THEN** the `proposed` event holds `low`, `high` and the method `median of last 10 merged`

#### Scenario: No estimate yet
- **WHEN** a project has fewer than five merged changes and a change is proposed
- **THEN** the `proposed` event records that there was no estimate, which differs from a missing field

#### Scenario: An older event
- **WHEN** the log holds a `proposed` or `shaped` event with no estimate field
- **THEN** it loads, and its estimate reads as not recorded

### Requirement: A change records the commit it started from

The `started` event SHALL record the full SHA the change's worktree was made from, beside the base branch name. It SHALL be read before the worktree is created. It SHALL be recorded once per change, on that event, and not on cost lines.

#### Scenario: A change starts
- **WHEN** a change starts from the branch `main`
- **THEN** its `started` event holds the branch name `main` and the SHA `main` pointed at when the worktree was made

### Requirement: Lines written before the fx build was recorded still load

Reading the logs SHALL accept a `started` event without the base SHA, an `attempt_ended` event without the fx build, and a ledger line without the fx build. Each SHALL read as empty.

#### Scenario: An old log
- **WHEN** `events.jsonl` holds a `started` and an `attempt_ended` without the new fields, and `costs.jsonl` holds a line without the fx build
- **THEN** the change loads and no command fails on those lines

### Requirement: Lines written before tokens still load

Reading the logs SHALL accept `costs.jsonl` lines and `AttemptEnded` events written without `tokens` or `model_id`, and SHALL treat both as absent. Old lines SHALL NOT be rewritten.

#### Scenario: An old ledger
- **WHEN** `costs.jsonl` and `events.jsonl` hold lines with no `tokens` or `model_id`
- **THEN** every command reads them, and `fx issues` still sums their `usd`

### Requirement: Resumed event

The log SHALL record a person resuming a failed change as `resumed { notes }`.

#### Scenario: Folding
- **WHEN** a log ends with `failed` or a lead `give_up` and then `resumed`
- **THEN** the change is no longer failed and its next step is the lead, or propose when it was never approved

### Requirement: Merge started event

When the person chooses merge, factory SHALL log `merge_started` before the merge begins. Folding it SHALL give a merging step in the merge lane with no stop, until `merged` or another event moves the change on. A log with no `merge_started` SHALL fold as before.

#### Scenario: Merge started, then merged
- **WHEN** a change at the merge stop gets `merge_started` and then `merged`
- **THEN** the step between them is merging with no stop, and after `merged` the change is gone

#### Scenario: Merge started, then a failure
- **WHEN** `merge_started` is followed by a failed check, or by `failed`
- **THEN** the change goes to the fix step, or to failed, and is no longer merging

### Requirement: The log stays readable across versions

`events.jsonl` and `costs.jsonl` SHALL be read back by every later `fx` build. A change SHALL NOT remove or retype a field, variant or event type that has been written; old values SHALL be mapped when read. Report types the log stores SHALL ignore unknown fields. A logged verdict whose state is `split` SHALL read as `explore`, and its `sub_issues` SHALL be ignored.

#### Scenario: A verdict from before explore
- **WHEN** the log holds a `triaged` event whose verdict has `"sub_issues":[]`, or the state `split`
- **THEN** `fx show` and `fx costs` read the whole log
- **AND** the `split` verdict reads as state `explore`

### Requirement: A fixture of every shape written

`tests/fixtures/events.jsonl` and `tests/fixtures/costs.jsonl` SHALL hold one line for each event type and field set `fx` has written, oldest first, and a test SHALL read every line of both through `Log` and fail on any error. Lines SHALL only be appended: a change that writes a new shape adds a line, and never edits or removes one. Each file SHALL say so in a comment at its top, and `AGENTS.md` SHALL carry the rule.

#### Scenario: A shape is no longer readable
- **WHEN** a change makes a fixture line fail to read
- **THEN** the test fails

### Requirement: Attempts keep their commit

When an attempt for propose, build or fix ends having produced a commit, its `attempt_ended` event SHALL hold `head`, the full SHA of that commit, and factory SHALL pin the commit with the local ref `refs/fx/<issue>/<attempt>`. The ref SHALL survive `git gc` and SHALL still resolve after the change is dropped or merged and its branch is deleted. No ref SHALL be pushed. An attempt that produced no commit SHALL have no `head` and no ref. `costs.jsonl` SHALL NOT hold `head` or any diff text. When the setting `keepAttempts` is `false`, no `head` SHALL be recorded and no ref made.

#### Scenario: A build is dropped
- **WHEN** a build attempt commits and the change is then dropped
- **THEN** its `attempt_ended` holds `head` and `refs/fx/<issue>/<attempt>` still resolves to it

#### Scenario: Keeping is off
- **WHEN** `keepAttempts` is `false` and a build attempt commits
- **THEN** its `attempt_ended` has no `head` and no `refs/fx/` ref exists

#### Scenario: A stuck attempt
- **WHEN** an attempt ends stuck without a commit
- **THEN** its `attempt_ended` has no `head`

### Requirement: Lines written before head was recorded still load

Reading the log SHALL accept an `attempt_ended` event without `head`, and `head` SHALL read as empty.

#### Scenario: An old log
- **WHEN** `events.jsonl` holds an `attempt_ended` with no `head`
- **THEN** the change loads and its `head` is empty

### Requirement: The judged event

After each review attempt ends with a report, factory SHALL append a `judged` event with `spec`, `spec_reason`, `human`, `human_reason` and `floors`, a list of the floor reasons that applied. The `human` SHALL be the highest of the previous current decision's, the reviewer's and the floor's. The event SHALL NOT change the change's next step.

#### Scenario: A review ends
- **WHEN** a reviewer reports `human` `none` on a diff that touches `Cargo.toml`
- **THEN** a `judged` event with `human` `merge` and `floors` holding `Cargo.toml` is appended

#### Scenario: Replaying
- **WHEN** the same events are folded with and without their `judged` events
- **THEN** the change's next step is the same
