# explore Specification

## Purpose
TBD - created by archiving change add-explorer-session. Update Purpose after archive.

## Requirements

### Requirement: The explorer's actions

Each explorer reply SHALL be chat text followed by one fenced json block `{"actions": [...]}`, the list possibly empty. The actions are `add_issue` (list `next` or `later`, title, summary, optional note, optional position), `remove_issue`, `move_issue` (list, optional position), `edit_issue` (title, summary, note), `set_outline` (outcome, decided) and `set_title` (title). fx SHALL apply them in order to the session's breakdown and change it in no other way. Drafts SHALL get ids `d1`, `d2`, … that are never reused in a session; Later lines `l1`, `l2`, …. An action that names an unknown item or that the item's state forbids SHALL be refused and the rest still applied. A missing or malformed block SHALL apply nothing. Refusals and the error SHALL be sent to the explorer at the start of the next prompt and shown on the message.

Drafts SHALL allow edit and remove; Later lines SHALL allow add, edit, remove, reorder and `move_issue` to `next`. A filed sub-issue `#N` SHALL allow `edit_issue` (title, summary as its body) and `remove_issue` only while it is waiting: open, with no live change and not queued. fx SHALL hold the edit or removal as pending in the session. An action on a queued, running or merged sub-issue, or any `move_issue` on one, SHALL be refused with a reason naming its state.

#### Scenario: Actions in order
- **WHEN** a reply adds a draft and then moves it to the top of Later
- **THEN** the breakdown holds one Later line and no draft

#### Scenario: A title is proposed
- **WHEN** a reply on a session with no parent sets the title "Plan big features" and later sets "Plan big features with the explorer"
- **THEN** the session's title is the second

#### Scenario: A title is refused
- **WHEN** a reply sets a blank title, one over 256 characters, or any title on a session whose parent exists
- **THEN** the action is refused with a reason, the title is unchanged and the rest are still applied

#### Scenario: Ids are not reused
- **WHEN** `d1` is removed and a draft is added
- **THEN** the new draft is `d2`

#### Scenario: Unknown item
- **WHEN** a reply removes `d9`, which does not exist, and adds a draft
- **THEN** the removal is refused with a reason and the draft is added

#### Scenario: Malformed block
- **WHEN** a reply ends without a json block, or with one that does not parse
- **THEN** no action is applied and the next prompt names the problem

#### Scenario: A waiting sub-issue
- **WHEN** a reply edits the title of waiting #147 and removes waiting #148
- **THEN** both are held as pending, #147 as edited and #148 as removed, and nothing is changed on GitHub

#### Scenario: A queued sub-issue
- **WHEN** a reply edits queued #147
- **THEN** the action is refused with "#147 is queued" and no pending change is held

#### Scenario: A running sub-issue
- **WHEN** a reply removes #147, which has a live change
- **THEN** the action is refused naming that it is running

#### Scenario: A merged sub-issue
- **WHEN** a reply edits merged #147
- **THEN** the action is refused naming that it is merged

#### Scenario: A closed sub-issue
- **WHEN** a reply edits #147, closed without merging
- **THEN** the action is refused with "there is no #147"

#### Scenario: Later lines and drafts
- **WHEN** a reply edits a Later line, promotes it to a draft and removes another draft
- **THEN** all three apply to the breakdown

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

`fx ui` SHALL serve, under `/api/issues/{n}/explore`: `POST` to start or return the open session; `GET` for its state, 404 when none is open; `POST …/messages` with `{"text"}` to send a message, 409 while the explorer is replying; `POST …/file` to file the breakdown, 404 when none is open and 409 while the explorer is replying or filing; `DELETE` to close. The state SHALL hold `busy`, `activity` (the title of the tool the agent is running, or "Filing"), `model`, `usd`, `messages` (each explorer message with its applied `actions` and `refused` reasons), `outline`, `next`, `later` and `filed` (the sub-issues with their states, whether each is `edited` or `removed` as pending, and `readOnly` unless waiting).

#### Scenario: Busy
- **WHEN** a message is sent while the explorer is replying
- **THEN** the response is 409 and the message is not sent

#### Scenario: No session
- **WHEN** `GET` is called with no session open
- **THEN** the response is 404

#### Scenario: Close
- **WHEN** `DELETE` is called
- **THEN** the session ends and `GET` is 404

#### Scenario: Filing while the explorer replies
- **WHEN** `POST …/file` is called while the explorer is replying
- **THEN** the response is 409 and nothing is created

### Requirement: File and triage

Filing SHALL, in order: create each Next draft as an issue with its title and summary and make it a sub-issue of the parent, in Next order, taking it out of Next once attached; write the outline and Later lines to the parent's body; apply the pending changes to filed sub-issues, an edit writing its title and body and a removal closing it as not planned; triage each new and each edited issue; and leave the drafts cleared. Each pending change SHALL be checked again against the sub-issue's state first, and one whose sub-issue is no longer waiting SHALL be reported and left unapplied. Triage SHALL run only here. The first failing step SHALL stop filing and be reported in the chat, and issues already created SHALL stay filed. The session SHALL stay open, and its next prompt SHALL say what was filed with the new numbers, what was applied, what was not and why.

#### Scenario: Filing
- **WHEN** two drafts, an edited waiting #147 and a removed waiting #148 are filed
- **THEN** the drafts become sub-issues in order, the parent's body holds the outline and Later lines, #147 has its new title and body, #148 is closed as not planned, and the two new issues and #147 are triaged

#### Scenario: Triage is stale after an edit
- **WHEN** #147 was triaged and its title is edited and filed
- **THEN** its triage basis differs from the verdict's and it is triaged again

#### Scenario: Queued since the edit
- **WHEN** #147 is edited, then queued, then filed
- **THEN** the edit is reported as not applied, #147 is unchanged and the rest is filed

#### Scenario: A step fails
- **WHEN** the second draft cannot be created
- **THEN** filing stops, the first draft stays filed and is out of Next, the chat says what failed, and the second draft remains

#### Scenario: The next prompt
- **WHEN** the person sends a message after filing
- **THEN** the prompt starts with the filed numbers and anything not applied

### Requirement: Exploring again

The parent's Explore button SHALL reopen the chat at any time. The first prompt SHALL give the explorer the filed sub-issues with their states and the Later lines. fx SHALL NOT prompt a person to explore a parent again, and SHALL NOT close a parent.

#### Scenario: Reopening
- **WHEN** Explore is started on a parent with a merged, a queued and a waiting sub-issue and one Later line
- **THEN** the first prompt lists the three with their states and the Later line

#### Scenario: Everything merged
- **WHEN** every sub-issue has merged and no Later line is left
- **THEN** the parent's status reads "All merged · close it" and fx closes nothing

### Requirement: Exploring from an idea

`fx ui` SHALL start a session with no issue behind it. Such a session SHALL be keyed by a draft key `d1`, `d2`, … that is never reused while `fx ui` runs, in the map that holds the sessions on issues. fx SHALL serve `POST /api/explore` with an optional `{"idea"}`, returning the new session's state with its `key`, and, under `/api/explore/{key}`, the routes of `/api/issues/{n}/explore` (`GET`, `…/messages`, `…/file`, `DELETE`) with the same statuses. When an idea is given it SHALL be the session's first message and the explorer's first turn answers it; otherwise the explorer asks what the person wants to build. The explorer's prompt for such a session SHALL say that there is no issue yet and ask for a title, through `set_title`, once the idea is clear. The state SHALL also hold `title` (empty until proposed), `key` and `number` (null until the parent exists). Nothing SHALL be created on GitHub, and no label, comment or body written, before the first File and triage.

#### Scenario: Starting with an idea
- **WHEN** `POST /api/explore` is called with `{"idea": "Let people explore from scratch"}`
- **THEN** the state's `key` is `d1`, its `number` is null, its first message is the idea, and `gh` has been called for nothing

#### Scenario: Starting with nothing
- **WHEN** `POST /api/explore` is called with no idea
- **THEN** the session opens and its first prompt tells the explorer there is no issue and no idea yet

#### Scenario: Two explorations
- **WHEN** `POST /api/explore` is called twice
- **THEN** the sessions are `d1` and `d2` and each keeps its own breakdown

### Requirement: The parent is created on the first filing

On the first File and triage of a session with no parent, fx SHALL, before any draft is filed, create an issue titled with the session's title and with the body `parent::render` gives for its outline, label it `fx: parent`, and make the session that issue's: the session SHALL be reachable under `/api/issues/{n}/explore` from then on, and the state's `number` SHALL be set. The draft key SHALL keep returning the session until it ends, so a page polling it does not lose it. Everything after that, drafts included, SHALL be as File and triage on an existing parent. With no drafts, filing SHALL create only the parent. There SHALL be no other way to create the parent. Filing a session with a blank title SHALL create nothing and say so in the chat, which the explorer's next prompt SHALL repeat. If a step after the issue is created fails, the session SHALL keep the parent's number, so that the next File and triage does not create a second parent, and the chat SHALL say what is left to do.

#### Scenario: Create, then file
- **WHEN** a session titled "Plan big features" with two drafts is filed
- **THEN** `gh` creates the parent, labels it `fx: parent`, and only then creates the two drafts and attaches them to it, and triages them

#### Scenario: No drafts
- **WHEN** a session with a title and an outline and no drafts is filed
- **THEN** the parent is created with the outline as its body and nothing else is created

#### Scenario: No title
- **WHEN** a session with drafts and no title is filed
- **THEN** nothing is created and the chat asks for a title

#### Scenario: The session becomes the parent's
- **WHEN** the parent is created as #170
- **THEN** `GET /api/issues/170/explore` returns the session, with `number` 170, and a message sent there reaches the same explorer

#### Scenario: Filing again
- **WHEN** a session whose parent exists is filed again
- **THEN** no second parent is created

### Requirement: An exploration that is not filed

Closing a session that has no parent SHALL create nothing on GitHub and write no label, comment or body. When it ends, fx SHALL still write its attempt to the ledger: with the parent's number when one was created, otherwise as an entry with issue 0, as for the work that belongs to no issue, and the same stage, role, next attempt number and cost. The transcript SHALL be written under the draft key and moved to the parent's others, as the first explore attempt, when the parent is created. Readers of the event log and the cost ledger SHALL accept an entry with issue 0.

#### Scenario: Discarded
- **WHEN** a session with two drafts and no parent is closed
- **THEN** `gh` has made no call that writes, and `costs.jsonl` holds an explore attempt with issue 0 and the session's cost

#### Scenario: Created, then closed
- **WHEN** the parent is created as #170 and the session is closed
- **THEN** the explore attempt and its cost are on #170 and the transcript is with #170's others
