## ADDED Requirements

### Requirement: Triage without queuing

`POST /api/issues/:n/triage` SHALL run the triager on issue #n as `fx triage <n>` does, and answer when triage ends. It SHALL write the verdict, kind label, stage label, body rewrite and verdict comment that the CLI writes. It SHALL NOT label the issue queued and SHALL NOT start a change, including when the verdict is `ready`. It SHALL refuse an issue that has a live change, with the message the CLI gives. When triage fails it SHALL answer with the error and leave the issue unchanged on GitHub.

#### Scenario: A ready verdict
- **WHEN** the page posts to `/api/issues/12/triage` and the triager's verdict is `ready`
- **THEN** #12 has `fx: ready`, its kind label and the verdict comment, it does not have `fx: queued`, and no change starts

#### Scenario: A live change
- **WHEN** the page posts to `/api/issues/12/triage` and #12 has a live change
- **THEN** the route answers with the CLI's refusal and #12 is unchanged

#### Scenario: A failed triage
- **WHEN** the triager fails
- **THEN** the route answers with the error and #12's labels, body and comments are unchanged

### Requirement: The reader offers Triage

The reader SHALL show a Triage action next to Queue on an open issue that has no live change and is not queued, and no Triage action on an issue with a live change. Using it SHALL post to the triage route. While the request runs the reader SHALL show that triage is running in place of Queue and Triage, and the page SHALL stay usable. When it ends the page SHALL refetch the issues, so the reader and the list show the new labels, and a failure SHALL show its error in the page's error line.

#### Scenario: A backlog issue
- **WHEN** the person opens an issue that has no live change
- **THEN** the reader shows Queue and Triage

#### Scenario: A live change
- **WHEN** the person opens an issue with a live change
- **THEN** the reader shows no Triage action

#### Scenario: Triage runs
- **WHEN** the person presses Triage
- **THEN** the reader shows that triage is running, the person can open other issues, and when it ends the reader and the backlog show the issue's new labels

#### Scenario: Triage fails
- **WHEN** triage fails
- **THEN** the page shows the error, the reader shows Queue and Triage again, and the issue is as it was
