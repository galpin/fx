## ADDED Requirements

### Requirement: The server drives changes

`fx ui` SHALL drive changes as `fx go` does, each on its own thread holding the change's lock, and SHALL never prompt: at every stop the change SHALL record its labels and wait for the page. While fewer changes run than the limit, the server SHALL start the next queued issues in issue-number order, at start, after a queue write, when a drive ends, and at least once a minute. An issue the server has started in this session SHALL NOT be started again by the scheduler. `POST /api/runs/:n/resume` SHALL drive a live change that no process drives, and SHALL refuse one that is driven.

#### Scenario: A queued issue starts
- **WHEN** #12 is queued, nothing runs and the limit is 2
- **THEN** the server triages #12 if it has no fresh ready verdict, shapes it, and stops with #12 labelled `fx: proposed` and `fx: needs you`

#### Scenario: At the limit
- **WHEN** two changes run and the limit is 2
- **THEN** a third queued issue waits until one of them stops

#### Scenario: Driven elsewhere
- **WHEN** `fx go 12` runs in a terminal
- **THEN** the server does not drive #12 and the runs route marks it as driven

### Requirement: The limit

`POST /api/limit/:n` SHALL set how many changes the server drives at once for the rest of its run, starting from the `limit` setting. `GET /api/runs` SHALL report it.

#### Scenario: Raise the limit
- **WHEN** the page posts `/api/limit/3` with two running and one queued
- **THEN** the queued issue starts

### Requirement: The runs route

`GET /api/runs` SHALL return the limit and every live change, each with its issue number, its next step and the lane that step belongs to (shape, build, check, review or merge), the stop it waits at if any (`approve`, `checkpoint`, `ask`, `merge` or `failed`) with that stop's detail, whether a process drives it, its attempts with stage, outcome and summary, its cost so far, and its pull request address.

#### Scenario: Waiting for approval
- **WHEN** #12's change is shaped and not approved
- **THEN** the route lists #12 with lane `shape`, stop `approve`, the proposal's summary, and `driven` false once the server's drive has returned

### Requirement: The Running panel

The page SHALL show the Running section in both views: every live change with a dot (signal when it needs the person, the working colour while an agent works on it), its number and title, a stage bar across the five lanes, and its state; changes that need the person first. The state SHALL read "Has a question" for a question, an approval or a checkpoint, "Ready for review" at the merge stop, "Stopped" for a live change no process drives (with a Resume action), and the step in progress otherwise. While an agent works on a change, the stage bar's current segment SHALL show in the working colour with a band sweeping across it. Under reduced motion the segment SHALL show the working colour with no band. The agent limit stepper SHALL show and change the limit. The Agents tab SHALL carry the count of changes that need the person. The Queue section SHALL be open on Issues and collapsed on Agents. Runs SHALL refetch when events arrive.

#### Scenario: Needs you first
- **WHEN** #15 is building and #18 waits for approval
- **THEN** the Running list shows #18 first with a signal dot and "Has a question", then #15, and the Agents tab shows 1

#### Scenario: Work in progress
- **WHEN** an agent is building #15
- **THEN** #15's dot and its Build segment show in the working colour, and a band sweeps across the segment
