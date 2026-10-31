# explore Specification

## Purpose
TBD - created by archiving change add-explorer-session. Update Purpose after archive.

## Requirements

### Requirement: The explorer's actions

Each explorer reply SHALL be chat text followed by one fenced json block `{"actions": [...]}`, the list possibly empty. The actions are `add_issue` (list `next` or `later`, title, summary, optional note, optional position), `remove_issue`, `move_issue` (list, optional position), `edit_issue` (title, summary, note) and `set_outline` (outcome, decided). fx SHALL apply them in order to the session's breakdown and change it in no other way. Drafts SHALL get ids `d1`, `d2`, … that are never reused in a session; Later lines `l1`, `l2`, …. An action that names an unknown item or that the item's state forbids SHALL be refused and the rest still applied. A missing or malformed block SHALL apply nothing. Refusals and the error SHALL be sent to the explorer at the start of the next prompt and shown on the message.

#### Scenario: Actions in order
- **WHEN** a reply adds a draft and then moves it to the top of Later
- **THEN** the breakdown holds one Later line and no draft

#### Scenario: Ids are not reused
- **WHEN** `d1` is removed and a draft is added
- **THEN** the new draft is `d2`

#### Scenario: Unknown item
- **WHEN** a reply removes `d9`, which does not exist, and adds a draft
- **THEN** the removal is refused with a reason and the draft is added

#### Scenario: Malformed block
- **WHEN** a reply ends without a json block, or with one that does not parse
- **THEN** no action is applied and the next prompt names the problem

### Requirement: One session per parent

fx SHALL keep at most one explorer session per issue, in `fx ui`, open across messages. Each person's message SHALL be sent to the same agent session. Closing SHALL end the session and discard its unfiled drafts. Opening Explore again SHALL start a new session. When a session ends, fx SHALL write one attempt on the issue to the ledger with stage `explore`, role `explorer`, the next attempt number and the session's cost, and write its transcript with the issue's others.

#### Scenario: Several messages
- **WHEN** the person sends three messages
- **THEN** the explorer answers each in one agent session and the breakdown holds every action applied

#### Scenario: Cost
- **WHEN** a session is closed
- **THEN** the costs file holds an explore attempt for the issue with the session's cost

### Requirement: Starting Explore

Starting Explore on an issue with a live change SHALL fail with "#N has a change; drop it with `fx drop N` first". Otherwise fx SHALL replace the issue's stage label with `fx: parent` and rewrite its body into the explore format, keeping a body not yet in that format under Original issue.

#### Scenario: A live change
- **WHEN** Explore starts on an issue with a live change
- **THEN** it is refused and the issue is unchanged

#### Scenario: A queued issue
- **WHEN** Explore starts on a queued issue
- **THEN** the issue is labelled `fx: parent` only and its old body is under Original issue

### Requirement: The explore API

`fx ui` SHALL serve, under `/api/issues/{n}/explore`: `POST` to start or return the open session; `GET` for its state, 404 when none is open; `POST …/messages` with `{"text"}` to send a message, 409 while the explorer is replying; `DELETE` to close. The state SHALL hold `busy`, `activity` (the title of the tool the agent is running), `model`, `usd`, `messages` (each explorer message with its applied `actions` and `refused` reasons), `outline`, `next`, `later` and `filed` (the sub-issues with their states).

#### Scenario: Busy
- **WHEN** a message is sent while the explorer is replying
- **THEN** the response is 409 and the message is not sent

#### Scenario: No session
- **WHEN** `GET` is called with no session open
- **THEN** the response is 404

#### Scenario: Close
- **WHEN** `DELETE` is called
- **THEN** the session ends and `GET` is 404
