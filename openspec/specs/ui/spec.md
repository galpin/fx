# ui Specification

## Purpose
TBD - created by archiving change highlight-changes-diff. Update Purpose after archive.

## Requirements

### Requirement: Syntax colour in the Changes tab

The Changes tab SHALL colour the code of each hunk line by the language of the file, chosen from its extension, using the theme tokens so it reads in the light and dark themes. Added, deleted and unchanged lines SHALL keep their tints, line numbers and signs. A file whose language is not recognised SHALL show as plain text. The diff SHALL still refetch on events and, while an attempt is open, every few seconds.

#### Scenario: A recognised file
- **WHEN** the person picks `src/cost.rs`
- **THEN** its keywords, strings and comments are coloured, and added lines keep the add tint

#### Scenario: An unrecognised file
- **WHEN** the person picks a file with an extension the tab has no language for
- **THEN** its code shows as plain text

#### Scenario: A comment spanning lines in a hunk
- **WHEN** a hunk holds a block comment over several lines
- **THEN** every line of the comment is coloured as a comment

### Requirement: The project shell routes

`POST /api/shell` SHALL start a login shell on a pseudo-terminal in the project checkout unless one still runs there, and SHALL return the path with home shown as `~`. `GET /api/shell` SHALL stream the shell as `GET /api/runs/:n/shell` does. `POST /api/shell/input` SHALL write `data` to it and `POST /api/shell/resize` SHALL set its `cols` and `rows`; both SHALL refuse when no shell runs. There SHALL be one such shell for the lifetime of `fx ui`. A second open, from the same page or another, SHALL reach the same session and replay what it kept. The shell SHALL not end when a stream closes. The server SHALL hang up the shell and the jobs on its terminal when `fx ui` stops. The per-change shell routes SHALL be unchanged.

#### Scenario: A second open reaches the same shell
- **WHEN** `POST /api/shell` is called, `echo fx-$((40+2))\r` is written, and `POST /api/shell` and `GET /api/shell` are called again
- **THEN** the second stream starts with `fx-42` and the working directory printed by `pwd` is the project checkout

#### Scenario: A command outlives its stream
- **WHEN** the shell runs `sleep 308 &`, the stream is closed, and a new stream is opened
- **THEN** the sleep still runs and the replay shows the command

#### Scenario: Stopping fx ui
- **WHEN** the shell runs `sleep 309 &` and `fx ui` stops
- **THEN** the sleep ends too

### Requirement: The Terminal modal

The project menu SHALL have a Terminal item, and `Ctrl` + `` ` `` SHALL toggle it, including while the terminal has focus without sending the chord to the shell. Open, it SHALL show the project shell in the `Terminal` component as a modal card centred over a darkened page, the same size as Explore and the workspace, over the Issues view, the Agents view and an open workspace, without moving or resizing them. Closing it, from the toggle, the shortcut or its close button, SHALL leave the shell running, and reopening SHALL show its output. When the shell ends, the pane SHALL say so and offer a New shell. While the drawer is closed after having been opened, output from the shell SHALL show a dot on the toggle, and opening the drawer SHALL clear it. `Esc` SHALL close the drawer, including while the terminal has focus, without sending it to the shell. The shortcut SHALL be listed in the design keymap.

#### Scenario: Work in the drawer on another view
- **WHEN** the person switches to Agents, opens the drawer, runs `just check` and closes it
- **THEN** the command keeps running, a dot shows when it prints, and reopening clears the dot and shows the output

#### Scenario: The workspace's terminal is unchanged
- **WHEN** a workspace is open on a change and its Terminal tab is shown
- **THEN** it is a shell in that change's worktree, separate from the drawer's

### Requirement: The agent panel scrolls

When its content is taller than the stage, the agent panel SHALL scroll within the stage, in every mode, so no control in it is out of reach. In merge mode the panel SHALL show the "Merge as one commit?" row, with its Merge button, before the commit message.

#### Scenario: A long commit message in merge mode

- **WHEN** a change waits at `Merge?` with a commit message taller than the stage and the user clicks Merge in the panel
- **THEN** the panel shows the "Merge as one commit?" row above the message
- **AND** the wheel scrolls the panel to the end of the message

#### Scenario: Another mode on a small stage

- **WHEN** the Revise, Edit message or Drop controls open and the panel is taller than the stage
- **THEN** the panel scrolls to reach every control in it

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

### Requirement: The agent panel is never clipped

While the agent panel is collapsed over the Agents view, everything in it SHALL stay visible whenever its content changes size, whether or not the page has refreshed its data. A control that opens inside the panel, such as the Revise notes box with its Cancel and Send notes buttons, SHALL show whole once it opens.

#### Scenario: Opening the Revise notes box

- **WHEN** a run waits at `Approve?` or `Merge?` and the user clicks Revise
- **THEN** the notes box and its Cancel and Send notes buttons are fully visible, or reachable by scrolling the panel when the stage is shorter than the panel

#### Scenario: Resizing the window with the panel open

- **WHEN** the panel is open and the window becomes taller or shorter
- **THEN** the panel is not cut off at its earlier size

#### Scenario: Expanding after the panel grew

- **WHEN** the user opens the Revise notes box and then expands the panel to the workspace
- **THEN** the panel still grows into the workspace with the existing transition

### Requirement: Answering and resuming in the workspace

When the change is not being driven and waits at the lead's question, its main action SHALL be Answer, in the agent panel and in the workspace footer. The workspace SHALL show a Question tab before Spec, Changes and Terminal, marked with the signal dot, and SHALL select it when the workspace opens at a question or a question arrives while it is open. The tab SHALL show the question, the options with the recommended one chosen and marked, a box to answer in the person's own words, and one Answer button that records the typed text if there is any and the chosen option otherwise; the server SHALL then drive the change on. In the workspace, Answer in the footer SHALL select the Question tab and SHALL not show while that tab is selected. In the agent panel, Answer SHALL open the workspace. When the change no longer waits at a question, the Question tab SHALL go away and a selected Question tab SHALL give way to Spec. When the change is not being driven, has no stop and has not failed, the workspace footer SHALL show a Resume action that resumes it, as the agent panel does.

#### Scenario: Opening at a question
- **WHEN** #12 waits at a question with two options and the person opens its workspace
- **THEN** the tabs are Question, Spec, Changes and Terminal, Question is selected, and it shows the question with the recommended option chosen

#### Scenario: Choosing an option
- **WHEN** the person chooses an option on the Question tab and selects Answer
- **THEN** the page posts `answer` with that option for #12 and the change carries on

#### Scenario: Answering in own words
- **WHEN** the person types an answer on the Question tab
- **THEN** no option stays chosen, and Answer posts `answer` with the typed text

#### Scenario: Answer from the agent panel
- **WHEN** #12 waits at a question and the person selects Answer in its agent panel
- **THEN** the workspace opens on the Question tab and nothing is posted

#### Scenario: Back to the question
- **WHEN** the person moves to the Spec tab and selects Answer in the workspace footer
- **THEN** the Question tab is selected again

#### Scenario: The question is answered
- **WHEN** #12 stops waiting at the question while its workspace is open
- **THEN** the Question tab goes away and Spec is selected

#### Scenario: A stopped run
- **WHEN** #12 stopped with no question and has not failed
- **THEN** the workspace footer shows Resume, and choosing it resumes #12

#### Scenario: Nothing to answer
- **WHEN** the change is driven, or has failed
- **THEN** the workspace shows no Question tab and no Resume

#### Scenario: The main action is in the footer
- **WHEN** a run waits at `Merge?` and its workspace is open
- **THEN** Merge is at the right of a footer row under the tabs' content, and the header holds no button but back-to-panel and Close

### Requirement: Creating an issue

`POST /api/issues` SHALL create an issue on the project's repository through `gh issue create` with `title` as its title and `body` as its description, and SHALL answer with the new issue's number. It SHALL refuse a blank title and SHALL accept a blank or missing description.

#### Scenario: A title and description
- **WHEN** the page posts `{ "title": "Reminders send twice", "body": "Seen on prod." }` to `/api/issues`
- **THEN** GitHub has a new open issue with that title and description, and the route answers with its number

#### Scenario: A title alone
- **WHEN** the page posts `{ "title": "Reminders send twice" }` to `/api/issues`
- **THEN** the issue is created with an empty description

#### Scenario: A blank title
- **WHEN** the page posts `{ "title": "  " }` to `/api/issues`
- **THEN** the route answers with an error and no issue is created

### Requirement: The Issues view creates an issue

The Backlog header SHALL show a New issue control. Using it SHALL open a composer in place of the reader with a title field, a Markdown description field, and Create and Cancel actions. Create SHALL be unavailable while the title is blank. Cmd or Ctrl Enter SHALL create, and Esc or Cancel SHALL close the composer. Creating SHALL post to the create route and the page SHALL refetch the issues, then select the new issue so it is highlighted in the backlog and shown in the reader. When the write fails the composer SHALL stay open, show the error and keep the title and description as typed.

#### Scenario: Create an issue
- **WHEN** the person presses New issue, enters a title and description and presses Create
- **THEN** the issue is created on GitHub, the composer closes, and after the refetch the new issue is selected in the backlog and shown in the reader

#### Scenario: Creation fails
- **WHEN** the person presses Create and GitHub refuses
- **THEN** the page shows the error and the composer keeps the title and description as typed, and the selection does not change

#### Scenario: Cancel
- **WHEN** the person presses Esc in the composer
- **THEN** the composer closes, nothing is created and the selection does not change

### Requirement: Where the cat sleeps

The hidden cat SHALL form, sleep and leave at the back right corner of the Agents floor, not at the centre, and SHALL be drawn smaller than it was at the centre. The cat SHALL stay inside the floor's outline on the canvas, with its hearts and snore on the canvas, and running changes SHALL keep clear of it while it sleeps. Clicking the cat SHALL pet it, and hovering it SHALL make it twitch, at that position. Under reduced motion the cat SHALL still form at once and SHALL NOT breathe, purr or snore.

#### Scenario: Summoned on an empty floor
- **WHEN** the cat is summoned
- **THEN** it forms and sleeps at the back right corner, not at the centre

#### Scenario: Many running changes
- **WHEN** the cat is summoned while many changes run
- **THEN** the running rows close up in front of the cat and do not cover it

#### Scenario: Pet at the corner
- **WHEN** the person clicks the cat at the corner
- **THEN** a heart shows and the cat purrs

#### Scenario: Clicking the centre
- **WHEN** the person clicks where the cat used to sleep
- **THEN** nothing is petted

#### Scenario: Dismissed
- **WHEN** the cat is dismissed
- **THEN** its particles fade at the corner

### Requirement: The Changes tab scrolls its panes independently
The Changes tab SHALL bound the changed-files list and the diff pane to the height of the tab, so that each scrolls on its own. Scrolling the diff SHALL leave the list in view, and a list with more files than fit SHALL scroll without moving the diff. At a narrow width the list and the diff MAY stack, and each SHALL still scroll within the tab rather than the tab scrolling as a whole.

#### Scenario: A long diff scrolls beside the list
- **WHEN** the person scrolls the diff of a file with more lines than fit
- **THEN** the changed-files list stays in view and the diff scrolls

#### Scenario: Many files scroll apart from the diff
- **WHEN** the change has more files than fit in the list and the person scrolls the list
- **THEN** the list scrolls and the diff stays where it is

### Requirement: A failed change can be resumed in the agent panel

The agent panel for a failed change SHALL offer Resume beside Drop. Resume SHALL open a notes field, as Revise does, and send the notes through `decide`; the server SHALL log `resumed` and drive the change.

#### Scenario: Resuming
- **WHEN** the person writes notes and confirms Resume on a failed change
- **THEN** the change is driven again and no longer shown as failed

### Requirement: Answer needs-info questions

For an issue whose latest triage verdict is needs info, the issue reader SHALL show its questions, except while triage is running on the issue. A question with options SHALL show them as one choice each, with the recommended one marked and preselected; a question without options SHALL show a text box. Submit SHALL be enabled only when every question has an answer, and SHALL post one comment with every question and its answer through `POST /api/issues/:n/answers`, which SHALL refuse a count of answers that differs from the stored questions. When the answers are posted, the page SHALL then triage the issue as the Triage action does, so the new verdict replaces the questions; if posting fails, the page SHALL NOT triage. Answering SHALL NOT itself change the label or verdict.

#### Scenario: Pick and submit
- **WHEN** the person opens a needs-info issue with two questions, changes one pick and submits
- **THEN** one comment is posted with both questions and the chosen answers

#### Scenario: Open question
- **WHEN** a question has no options
- **THEN** Submit stays disabled until text is typed in its box

#### Scenario: Questions have changed
- **WHEN** answers are posted whose count differs from the latest verdict's questions
- **THEN** the route refuses and nothing is posted

#### Scenario: Triaged again after answering
- **WHEN** the person submits answers to #12 and the answers are posted
- **THEN** the page posts to `/api/issues/12/triage`, the reader shows that triage is running with no question form, and when it ends the reader shows the new verdict's questions, or none if the issue is no longer in needs info

#### Scenario: Answers fail to post
- **WHEN** posting the answers fails
- **THEN** the page does not triage, shows the error, and the form stays

### Requirement: Remove an issue from the reader

The issue reader SHALL offer Close at the bottom of the reader, after the description and comments, on an open issue that has no live change; the header SHALL NOT offer it. Close SHALL open a modal dialog that says the issue closes on GitHub as not planned, with Cancel and Close actions, and that blocks the page behind it. Cancel, Esc and a click outside the dialog SHALL close the dialog and leave the issue open. Confirming SHALL close the issue on GitHub as not planned through `DELETE /api/issues/{n}`, and the issue SHALL leave the open list. For an issue with a live change the route SHALL close nothing and answer with an error that says to run `fx drop {n}` first, and the page SHALL show that error.

#### Scenario: Confirmed
- **WHEN** a person chooses Close at the bottom of #7 and confirms in the dialog
- **THEN** #7 is closed as not planned and is no longer in the open list

#### Scenario: Cancelled
- **WHEN** a person chooses Close on #7 and then presses Esc or chooses Cancel
- **THEN** the dialog closes and #7 stays open

#### Scenario: Live change
- **WHEN** the route is called for an issue with a live change
- **THEN** the issue stays open and the error names `fx drop`

### Requirement: The floor tells merge states apart

For a change at the merge stop that nothing drives, the floor SHALL show it under needs you as "Ready for review". For one at the merge stop that a process drives, a terminal waiting at **Merge?**, it SHALL show it under needs you as "waiting in a terminal". For a merging step that a process drives, it SHALL show it as working, "merging". A merging step that nothing drives SHALL show as "Stopped".

#### Scenario: Waiting for the person
- **WHEN** the change is at the merge stop and not driven
- **THEN** it needs you, reading "Ready for review"

#### Scenario: A terminal at Merge?
- **WHEN** the change is at the merge stop and driven
- **THEN** it needs you, reading "waiting in a terminal"

#### Scenario: Merging
- **WHEN** the step is merging and driven
- **THEN** it is working, reading "merging", and not under needs you

#### Scenario: An interrupted merge
- **WHEN** the step is merging and not driven
- **THEN** it reads "Stopped"

### Requirement: Approving in the workspace collapses it

Clicking Approve in the workspace footer SHALL send the approval and SHALL collapse the workspace to the panel at once, as the collapse button does, without waiting for the approval to finish. Other footer actions SHALL not collapse the workspace on account of this requirement.

#### Scenario: Approving from the workspace

- **WHEN** a run waits at `Approve?` and the user clicks Approve in the workspace footer
- **THEN** the approval is sent and the workspace collapses to the panel immediately

#### Scenario: Going on from the workspace

- **WHEN** the user clicks Go on in the workspace footer
- **THEN** the decision is sent and the workspace stays open

### Requirement: Parents in the issues route

For each open issue labelled `fx: parent`, `GET /api/issues` SHALL fetch its sub-issues once and add to its row `parent`: its `subIssues` (number, title, `state` of `merged`, `running`, `queued` or `waiting`, and `phase`), its `later` lines, its `outline` (`outcome`, `decided`), its `status` text as `fx` words it, and `usd`, the cost ledger's sum for the parent and each listed sub-issue. Closed merged sub-issues SHALL stay in `subIssues`; one closed without merging SHALL NOT. A parent whose body does not parse SHALL still be listed, with an empty outline and no Later lines. Every open issue that is a sub-issue of a listed parent SHALL carry `partOf`, the parent's number. Other issues SHALL cost no extra `gh` call.

#### Scenario: A parent with sub-issues
- **WHEN** #140 is `fx: parent` with sub-issues #141 (merged), #142 (live) and #143 (queued), and two Later lines
- **THEN** its row has `parent.status` "1 merged · 1 running · 1 queued · 2 later", `usd` summing the ledger for #140 to #143, and #142 and #143 carry `"partOf": 140`

#### Scenario: A sub-issue dropped
- **WHEN** a sub-issue of #140 is closed without a merge
- **THEN** it is absent from `parent.subIssues`

### Requirement: Parents in the Issues view

The backlog SHALL stay a flat list. A sub-issue of a listed parent SHALL show "part of #N" in muted text on its row, and a parent row SHALL show `merged/total`. The reader of a parent SHALL show a `parent` chip beside the kind chip, a bar with one segment per sub-issue and Later line, the status line with "$N.NN so far", the outline's Outcome and Decided as cards, the sub-issues with their stage, and the Later lines. Each sub-issue row that is in the backlog SHALL be a keyboard-focusable link that selects that sub-issue in the Issues view; a sub-issue not in the backlog, and every Later line, SHALL stay plain text. Its one action SHALL be Explore, which starts the explorer session and opens the Explore workspace. Running and Queue rows of a sub-issue SHALL show "part of #N" in muted text. Nothing about a parent SHALL appear under Needs you, and the floor SHALL be unchanged.

#### Scenario: Flat backlog
- **WHEN** #144 is a sub-issue of listed parent #140
- **THEN** #144 and #140 are both top-level rows, #144 reads "part of #140", and #140 shows `1/5`

#### Scenario: Running row
- **WHEN** #142, a sub-issue of #140, is running
- **THEN** its Running row reads "part of #140"

#### Scenario: Explore enabled
- **WHEN** a person presses Explore on parent #140
- **THEN** `POST /api/issues/140/explore` is called and the Explore workspace opens

#### Scenario: Open a sub-issue
- **WHEN** a person activates the row of listed sub-issue #144 in the Sub-issues card of #140
- **THEN** #144 is selected and its reader opens in the Issues view

#### Scenario: Sub-issue not in the backlog
- **WHEN** sub-issue #141 of #140 is merged and not in the backlog
- **THEN** its row in the Sub-issues card is plain text, not a link

### Requirement: The Explore workspace

The Explore workspace SHALL poll `GET /api/issues/{n}/explore` every second while `busy` and every five seconds otherwise. Its header SHALL show the issue link and title, "Exploring", "explorer · {model} · ${usd}", and Close. **File and triage N issues** (N the Next drafts) SHALL sit at the foot of the Breakdown panel, not in the header; it SHALL call `POST /api/issues/{n}/explore/file`, and SHALL be disabled while `busy`. Its tabs SHALL be Chat, Outline and Terminal; Terminal SHALL be the project shell and start the first time it shows. The Breakdown panel SHALL mark a pending edited sub-issue "edited" and strike through a pending removed one. A filed sub-issue that is not waiting SHALL show its state and no way to change it. When a filing ends, the Chat tab SHALL show a status line and the workspace SHALL stay open. After issues were filed it SHALL read "Filed N issues" with a link to each, and say the chat can carry on or be closed. If the filing stopped, or the file request failed, it SHALL show the reason, from the "Filing stopped" line or the request's error. A new filing, or Close, SHALL clear it.

#### Scenario: Filing
- **WHEN** a person presses File and triage 3 issues
- **THEN** `POST /api/issues/{n}/explore/file` is called and the chat shows the working dot until `busy` ends

#### Scenario: File and triage is in the Breakdown
- **WHEN** the Explore workspace shows the Chat tab
- **THEN** File and triage is at the foot of the Breakdown panel and the header holds no button but Close

#### Scenario: Filing finished
- **WHEN** a filing ends and three issues are newly in `filed`
- **THEN** the Chat tab shows "Filed 3 issues" with a link to each, says the chat can carry on or be closed, and the workspace stays open

#### Scenario: Filing stopped
- **WHEN** a filing ends with a new "Filing stopped: …" message
- **THEN** the Chat tab shows that reason as an alert and no "Filed" message

#### Scenario: File request refused
- **WHEN** `POST /api/issues/{n}/explore/file` fails
- **THEN** the Chat tab shows the error as an alert

#### Scenario: Pending marks
- **WHEN** the state holds #147 as edited and #148 as removed
- **THEN** #147 reads "edited" and #148 is struck through
#### Scenario: Actions apply
- **WHEN** the explorer replies adding two drafts, then the person asks to drop one and the explorer replies removing it
- **THEN** the second message shows `− title` struck through with the title it was added under, and the Breakdown lists one draft

#### Scenario: Busy
- **WHEN** the state is `busy` with activity "Reading drive.rs"
- **THEN** the chat shows the working dot and "Reading drive.rs", the reply box is disabled, and the state is polled every second

#### Scenario: Refusal
- **WHEN** an explorer message has a refused reason
- **THEN** it shows in muted text under that message

#### Scenario: Closing with drafts
- **WHEN** three drafts are unfiled and the person presses Close
- **THEN** the dialog asks "Close the chat? 3 drafts aren't filed and will be lost." and `DELETE` is called only once they confirm

#### Scenario: Closing with none
- **WHEN** no draft is unfiled and the person presses Close
- **THEN** `DELETE` is called and the workspace closes

### Requirement: The terminal fits its window

The `Terminal` component, in the Workspace's Terminal tab and in the Terminal modal, SHALL size its rows to the space below its header, so that the last row stays inside the visible window while output scrolls and no row is clipped. The page SHALL be as tall as the visible window, not the browser's largest viewport.

#### Scenario: Output that scrolls in the Workspace
- **WHEN** a Workspace's Terminal tab shows a shell that has printed more rows than fit
- **THEN** the last row, with the prompt, is fully visible above the window edge and the shell's row count matches the rows shown

### Requirement: Exploring from an idea in the UI

The Issues view SHALL have an **Explore** button beside New issue, and the add bar SHALL show a row "Explore '{text}'" whenever text is typed; either SHALL call `POST /api/explore` (with the typed text as `idea` for the row) and open the Explore workspace on the session it returns, polling `GET /api/explore/{key}`. Until the state holds a `number`, the header SHALL show the state's `title`, or "New exploration" when it is empty, in place of the issue link and title, and File and triage SHALL call `POST /api/explore/{key}/file`. Once the state holds a `number`, the workspace SHALL switch to the `/api/issues/{n}/explore` routes, show the issue link and title as for any parent, and the Issues list SHALL reload. Closing a session with no parent and at least one sent message SHALL ask "Discard this exploration?" before `DELETE` is called; with none it SHALL close at once.

#### Scenario: The button
- **WHEN** a person presses Explore beside New issue
- **THEN** `POST /api/explore` is called and the workspace opens with the header "New exploration"

#### Scenario: The add bar row
- **WHEN** a person types "offline mode" in the add bar and chooses "Explore 'offline mode'"
- **THEN** `POST /api/explore` is called with that idea, the bar closes, and the workspace opens

#### Scenario: A proposed title
- **WHEN** the state's title becomes "Work offline"
- **THEN** the header shows "Work offline"

#### Scenario: The parent appears
- **WHEN** the state gains `number` 170
- **THEN** the header shows `#170` and the title, File and triage and the polling use `/api/issues/170/explore`, and the Issues list reloads

#### Scenario: Discarding
- **WHEN** a person who has sent a message presses Close before anything is filed
- **THEN** the dialog asks "Discard this exploration?" and `DELETE /api/explore/{key}` is called only once they confirm

#### Scenario: Closing an empty chat
- **WHEN** a person presses Close before sending a message
- **THEN** `DELETE` is called and the workspace closes

### Requirement: The Spec tab scrolls its panes independently
The Spec tab SHALL bound the document list and the document body to the height of the tab, so that each scrolls on its own, as the Changes tab does. Scrolling the body SHALL leave the list in view, and a list with more documents than fit SHALL scroll without moving the body. At a narrow width the list and the body MAY stack.

#### Scenario: A long document scrolls beside the list
- **WHEN** the person scrolls the body of a document taller than the tab
- **THEN** the document list stays in view and the body scrolls

#### Scenario: Many documents scroll apart from the body
- **WHEN** the change has more documents than fit in the list and the person scrolls the list
- **THEN** the list scrolls and the body stays where it is

### Requirement: Drop is offered at every stop

The agent panel SHALL offer Drop on every live change that is not being driven: at Failed, at Approve, at Merge, at a checkpoint stop, while a question waits, and when the change has no stop. Drop SHALL open the inline "Throw this change away?" confirm and send nothing until it is confirmed. Confirming SHALL post `drop` to `/api/runs/:n/decide`, and the change SHALL leave the live list. The panel SHALL NOT offer Drop on a change that is being driven.

#### Scenario: Dropping at Merge
- **WHEN** a change waits at Merge and the person chooses Drop
- **THEN** the panel asks "Throw this change away?" and sends nothing yet
- **AND** confirming posts `drop` to `decide`

#### Scenario: Dropping while a question waits
- **WHEN** a change waits on a question and the person chooses Drop, then confirms
- **THEN** `drop` is posted to `decide`

#### Scenario: Dropping a change with no stop
- **WHEN** a change has no stop and is not driven
- **THEN** the panel offers Resume and Drop

#### Scenario: A driven change
- **WHEN** a command is driving the change
- **THEN** the panel offers no Drop

### Requirement: Floating controls replace the header

The page SHALL have no header row. The mark and the Issues/Agents switch, with the activity mark on Agents, SHALL float 16px from the top left of both views, followed by a + button that opens the command bar. The page's tools (Terminal, Activity and the theme) SHALL live in the project menu on the mark, not in a group of their own. Each group SHALL be 32px tall with 26px buttons, a `--card` fill, an `--input` border, radius 8 and the small shadow; the selected option inside a group SHALL be `--muted` with an `--input` inset outline. The content of each view SHALL start 64px from the top, so that nothing sits under the groups.

#### Scenario: Both views
- **WHEN** the person switches between Issues and Agents
- **THEN** the mark and switch stay in place; the Backlog heading and the floor's Running card start 64px from the top, under them, and the reader's title and the Running heading start 16px from the top

### Requirement: The project popover links to the repository

Clicking the mark SHALL open the project menu under it: the repo name, the checkout's branch and path as `{branch} · {path}` (the home directory shown as `~`), then Terminal (with its shortcut and a dot while the shell has output not yet seen), Activity (with its shortcut and a count of new events), the theme toggle, then Open on GitHub. Choosing Terminal or Activity SHALL close the menu. The mark SHALL carry no dot, and a new event SHALL play the mark's motion. The menu SHALL open 64px from the top of the page, with its left edge 16px from the page's left edge. On Agents it SHALL be 320px wide and lie exactly over the Running card; on Issues it SHALL be 268px wide and stay inside the Backlog column. While the menu is open on Agents, the Running card SHALL fade out (opacity 0, `t-ui`, pointer events off) and SHALL fade back when the menu closes. `GET /api/project` SHALL return `{ repo, branch, path }`, and the page SHALL call it only when the popover opens. For a repo named `owner/name` the link SHALL go to `https://github.com/owner/name`; for `host/owner/name` to `https://host/owner/name`. The link SHALL open in a new tab without giving the new page access to the opener and SHALL be reachable by keyboard with a visible focus style. When the repo name is empty or does not have two or three segments, the popover SHALL show no link. Esc or a click outside SHALL close it. The mark's motion SHALL play when the pointer moves onto the mark.

#### Scenario: A github.com repo
- **WHEN** the repo is `galpin/factory` on branch `main` at `~/r/factory` and the person clicks the mark
- **THEN** the popover shows `galpin/factory`, `main · ~/r/factory` and Open on GitHub, which goes to `https://github.com/galpin/factory` in a new tab

#### Scenario: A repo on another host
- **WHEN** the repo is `git.example.com/acme/widgets`
- **THEN** Open on GitHub goes to `https://git.example.com/acme/widgets`

#### Scenario: No usable repo name
- **WHEN** the repo name is empty
- **THEN** the popover shows no link

#### Scenario: Menu over the Running card
- **WHEN** the person opens the menu on Agents
- **THEN** the menu is 320px wide, 64px from the top, over the Running card, which fades out and ignores the pointer until the menu closes

#### Scenario: Menu on Issues
- **WHEN** the person opens the menu on Issues
- **THEN** the menu is 268px wide, 64px from the top, inside the Backlog column

#### Scenario: Something new
- **WHEN** there are new events or unseen shell output
- **THEN** the mark shows no dot, Activity shows its count and Terminal its dot, and a new event plays the mark's motion

### Requirement: The command bar

`⌘K` and the `N` key, which SHALL NOT fire while typing, SHALL open the command bar, a 560px card 16px from the top centre, over a dimmed page. The + button after the switch SHALL open it too. The bar SHALL have one field. With text in it, its first row SHALL read "Add ‘{text}’" with ↵, and Enter on non-blank text SHALL split it into a title and body as `fx add` does, post to `/api/issues`, then post to `/api/issues/:n/triage`, clear the field and keep the bar open. A row "Explore ‘{text}’" SHALL follow it while the field has text. Esc or a click outside SHALL close the bar. Under the rows the bar SHALL list the issues added since it opened, each with its number and title and "Triaging…" until the verdict lands, then the triager's title and its kind or stage. A failed add or triage SHALL show its error on that row. The list SHALL live only in the page.

#### Scenario: Open and add
- **WHEN** the person presses `N` in either view, types an idea and presses Enter
- **THEN** the bar stays open with an empty field, lists the idea with its issue number and "Triaging…", and when triage ends shows the triager's title and kind or stage

#### Scenario: Several in a row
- **WHEN** the person adds a second idea while the first is triaging
- **THEN** both are listed and each shows its own verdict when it lands

#### Scenario: Typing N
- **WHEN** the person types `n` in the bar's field
- **THEN** the letter is typed and no second bar opens

#### Scenario: ⌘K
- **WHEN** the person presses `⌘K` in either view
- **THEN** the command bar opens with its field focused

#### Scenario: Close
- **WHEN** the person presses Esc in the bar and opens it again
- **THEN** the bar closes and the list of added issues is empty

#### Scenario: Triage fails
- **WHEN** triage of an added idea fails
- **THEN** its row shows the error and the issue stays filed

### Requirement: Centre layers dim the page

The command bar, Explore, the workspace, the Terminal modal and confirmation dialogs SHALL show over a `--scrim` fill (Crust at 40% in Latte, 70% in Mocha) that covers the whole page, the floating groups included. Explore, the workspace and the Terminal SHALL be the same centred dialog, at most 1280px wide and 860px tall with at least 64px of page around them. A click on the dim SHALL close the Terminal and collapse the workspace to its panel, and SHALL do nothing to Explore. The agent panel and Activity SHALL not dim the page.

#### Scenario: The command bar dims
- **WHEN** the command bar opens on the Agents view
- **THEN** the floor and the groups are dimmed and the bar is not

#### Scenario: The workspace is a centred dialog
- **WHEN** the person opens the workspace from a change's agent panel on a 1440 × 900 window
- **THEN** it grows out of the panel to show centred, 1280px wide with 64px of dimmed page above and below, and a click on the dim shrinks it back into the panel

#### Scenario: The agent panel does not dim
- **WHEN** the agent panel is open
- **THEN** the floor is not dimmed and the needs-you pulse still shows

### Requirement: Activity in the right-hand column

Activity SHALL be a 340px card in the right-hand column, 16px from the top and bottom, over the view without resizing it. It SHALL slide in from the right and out the same way. Opening Activity SHALL close the agent panel, and opening the agent panel SHALL close Activity.

#### Scenario: One at a time
- **WHEN** Activity is open on the Agents view and the person clicks a change on the floor
- **THEN** Activity closes and the change's agent panel opens in its place

### Requirement: The reader links the issue number to GitHub

The header line of the issue reader SHALL show `#<number>` as a link to the issue's `url`. The link SHALL open in a new tab without giving the new page access to the opener, and SHALL have the title `Open issue #<number>`. The rest of the header line SHALL be unchanged. The rows of the Issues list SHALL keep showing the number as plain text.

#### Scenario: Opening the issue on GitHub
- **WHEN** a person reads issue 7 whose `url` is `https://github.com/galpin/factory/issues/7`
- **THEN** `#7` in the header line is a link to that URL that opens in a new tab

### Requirement: The command bar's triage shows in the reader

While a triage started from the command bar runs, the reader of that issue SHALL show "Triaging…" in place of Queue and Triage, as when Triage is pressed in the reader, and the `q` shortcut SHALL NOT queue it. The mark SHALL clear when the triage ends, whether it succeeds or fails.

#### Scenario: Reader opened during the bar's triage
- **WHEN** an idea is added from the command bar and its issue is opened in the Issues view before triage ends
- **THEN** the reader shows "Triaging…" and no Queue or Triage until triage ends

### Requirement: Dropping an orphaned change

The `drop` action of `POST /api/runs/:n/decide` SHALL NOT need the issue to exist on GitHub. The agent view SHALL stop listing the change once the drop is recorded.

#### Scenario: Issue deleted
- **WHEN** #12's issue was deleted on GitHub and the page posts `{ "action": "drop" }`
- **THEN** the response succeeds and #12 leaves the Agents view

### Requirement: Close is set apart from the comment form

The issue reader SHALL draw a horizontal separator across the section between the comment form and the Close button, in the theme's border colour. It SHALL show only when Close shows.

#### Scenario: Close shows
- **WHEN** a person reads an open issue with no live change
- **THEN** a separator divides the comment form from Close

#### Scenario: Close hidden
- **WHEN** a person reads an issue with a live change
- **THEN** no separator shows below the comment form

### Requirement: The Issues view keeps both sidebars in place

When the Backlog and the Running and queue sidebars sit beside the issue detail, scrolling the detail SHALL leave both in view, and either SHALL scroll within itself when its content is taller than the view. Where the sidebars wrap under the detail, they MAY scroll with it.

#### Scenario: A long issue scrolls between fixed sidebars
- **WHEN** the person scrolls an issue whose detail is taller than the view, at a width where both sidebars sit beside it
- **THEN** the detail scrolls and the Backlog and the Running and queue sidebars stay where they are

#### Scenario: A long queue scrolls in its sidebar
- **WHEN** the queue has more entries than fit in the Running and queue sidebar
- **THEN** the sidebar scrolls within itself and the detail does not move

#### Scenario: A narrow view stacks the sidebars
- **WHEN** the view is too narrow for the Running and queue sidebar to sit beside the detail
- **THEN** it sits under the detail and scrolls with it

### Requirement: The Agents tab shows agent activity as particles

After the word Agents, the tab SHALL hold a 20px canvas in place of a count. It SHALL draw one particle per running change, a change an agent works on or one that needs you, and at least 3, repeating the changes' kinds. A working change's particle SHALL be `--working` and a needs-you change's `--signal`, read from the tokens, and the canvas SHALL redraw when the theme changes. While any agent works, the beat SHALL be 4.8s, with or without a change that needs you. In each beat the particles SHALL spiral in from a ring of about 5px over the first 45%, hold gathered until 62%, then spiral out with a gentle swirl; needs-you particles SHALL use a tighter lane at 0.75 of that radius. The cluster SHALL NOT turn while it holds, and each particle SHALL draw a short fading tail of about 3 earlier positions. When no agent works and a change needs you, the particles SHALL rest on the needs-you lane, evenly spaced at 0.75 of the ring radius (about 3.75px) with the first at the top, each a dot of about 1.4px, with no swirl, spin, movement or tails and nothing at the centre, and only their opacity SHALL pulse in `--signal` every 2.2s, independent of the beat. With no running changes the canvas SHALL NOT show. Under `prefers-reduced-motion` no animation SHALL run and the particles SHALL draw no tails: when no agent works and a change needs you they SHALL rest on the needs-you lane at full opacity, otherwise they SHALL rest gathered. Drawing SHALL stop while the page is hidden. The tab SHALL have an aria-label saying how many changes need you and how many agents are working.

#### Scenario: Agents only working
- **WHEN** two changes are driven and none needs the person
- **THEN** three Teal particles move on a 4.8s beat, with short tails and no spin while they hold

#### Scenario: A change needs you
- **WHEN** one change is working and one needs the person
- **THEN** the mark has a Teal and an orange particle among at least 3, on a 4.8s beat

#### Scenario: Only needs-you changes
- **WHEN** no change is working and one needs the person
- **THEN** at least 3 orange particles rest evenly spaced on a 3.75px lane, the first at the top, with no centre smudge, and only their opacity pulses every 2.2s

#### Scenario: Nothing running
- **WHEN** no change is working or needs the person
- **THEN** the tab shows only the word Agents

#### Scenario: Reduced motion
- **WHEN** the person prefers reduced motion
- **THEN** with only needs-you changes the particles rest on the lane at full opacity, otherwise gathered, with no tails, and nothing animates

### Requirement: The Backlog keeps every open issue

The Issues view's Backlog list SHALL hold every open issue, queued and running ones included, in the order the issues route returns them, and its header SHALL show how many issues are open. A queued issue's row SHALL show "queued N" in muted text, where N is its place in the queue. A row whose issue has a live change SHALL show the Running list's dot and stage: the Teal working dot and the stage while an agent works, the signal dot and "needs you" when the change needs the person. The Running and Queue lists SHALL be unchanged.

#### Scenario: A queued issue stays
- **WHEN** #21 is the second queued issue
- **THEN** #21 stays in the Backlog in its usual position and its row reads "queued 2" in muted text

#### Scenario: A running issue stays
- **WHEN** #15 is being built
- **THEN** #15 stays in the Backlog and its row shows the Teal working dot and "building"

#### Scenario: A running issue needs you
- **WHEN** the change for #18 needs the person
- **THEN** #18's row shows the signal dot and "needs you"

#### Scenario: The count
- **WHEN** four issues are open, one queued and one running
- **THEN** the Backlog header reads "4 open"

### Requirement: The Explore reply box takes several lines

The Explore chat's reply box SHALL accept line breaks, keep the line breaks of pasted text, grow with its content up to a limit and scroll beyond it. Enter SHALL send the reply, Shift+Enter SHALL insert a line break without sending, and Enter during IME composition SHALL NOT send. The box SHALL keep the accessible name "Reply". A sent message SHALL show its line breaks in the chat log.

#### Scenario: Shift+Enter
- **WHEN** a person types text in the reply box and presses Shift+Enter
- **THEN** a line break is inserted and nothing is sent

#### Scenario: Enter sends
- **WHEN** a person types "Add a test" in the reply box and presses Enter
- **THEN** the reply is sent and, once it succeeds, the box is cleared

#### Scenario: Composing
- **WHEN** a person presses Enter to confirm an IME composition
- **THEN** nothing is sent

#### Scenario: Pasted lines
- **WHEN** a person pastes three lines into the reply box
- **THEN** the box holds all three lines, and the sent message shows them on three lines in the chat log

#### Scenario: A failed send
- **WHEN** sending fails
- **THEN** the box keeps its text, line breaks included

### Requirement: Start a yolo change from the UI

`POST /api/issues/:n/yolo` SHALL start issue #n as a yolo change, as `fx go <n> --yolo` does, and answer when the change has started. It SHALL refuse an issue that has a live change, with the message the CLI gives, and a parent issue, as the queue route does, and in both cases SHALL start nothing. It SHALL NOT wait for the concurrency limit.

#### Scenario: An issue with no live change
- **WHEN** `POST /api/issues/12/yolo` is called and #12 has no live change
- **THEN** a change starts for #12 whose `started` event has `yolo` true

#### Scenario: An issue with a live change
- **WHEN** `POST /api/issues/12/yolo` is called and #12 has a live change
- **THEN** the response is an error and no event is appended

### Requirement: Yolo changes are marked

`GET /api/issues` rows and `GET /api/runs` rows SHALL carry `yolo`, true when the `started` event of the issue's current change has `yolo` true and false otherwise. The page SHALL mark a yolo change in the Issues list and reader, Running, the agent panel and the workspace header, and SHALL NOT mark any other change. The activity feed SHALL show a `started` event with `yolo` true as "started (yolo)".

#### Scenario: A yolo change in the lists
- **WHEN** #12's current change started with `yolo` true
- **THEN** its row in both routes has `"yolo": true` and the page shows the mark wherever it shows #12

#### Scenario: The started line
- **WHEN** a `started` event with `yolo` true reaches the feed
- **THEN** the line reads "started (yolo)"

### Requirement: Yolo action in the Issues reader

The reader SHALL show a Yolo action beside Queue and Triage on an open issue that has no live change, is not queued and is not a parent. Using it SHALL post to the yolo route, and a failure SHALL show its error in the page's error line.

#### Scenario: Pressing Yolo
- **WHEN** the person presses Yolo on #12
- **THEN** the page posts to `issues/12/yolo` and refetches the issues

#### Scenario: A live change
- **WHEN** #12 has a live change
- **THEN** the reader shows no Yolo action

### Requirement: The tab title names the project

The UI SHALL set the browser tab title to the project's repo name followed by " - fx", using the same `repo` value the project button shows. While the repo name is not known, the title SHALL be "fx".

#### Scenario: The project has loaded
- **WHEN** the UI has loaded the project `galpin/factory`
- **THEN** the tab title is "galpin/factory - fx"

#### Scenario: The project has not loaded
- **WHEN** the repo name is not yet known
- **THEN** the tab title is "fx"

### Requirement: Reload quickly while a stopped run is held

The page SHALL reload the issues and runs every 60 seconds and on window focus. While any run is `driven` and has a `stop`, it SHALL reload every second instead, and SHALL return to every 60 seconds once no run is. This lets the agent panel show its buttons soon after the process lets go of a stopped change.

#### Scenario: Held at a stop
- **WHEN** a run is `driven` with a `stop`, and 1 second passes
- **THEN** the page has reloaded the runs again

#### Scenario: Process lets go
- **WHEN** the reload shows that run with `driven: false`
- **THEN** the agent panel shows its buttons, and the page goes back to reloading every 60 seconds

### Requirement: The Spec tab reads the open document aloud
The Spec tab SHALL offer Read, Pause/Resume and Stop controls and a Speed control for the open document, using the browser's speech. The Speed control SHALL set how fast the document is read, and changing it while reading SHALL continue from the word being spoken at the new speed. While reading, the Spec tab SHALL highlight the word being spoken in the rendered document, moving it with the speech, in both the light and dark themes. The highlight SHALL be removed when reading stops or finishes. Reading SHALL stop when another document is picked, when the open document's text changes, and when the Spec tab is left. When the browser cannot speak, the controls SHALL be disabled.

#### Scenario: Reading a document
- **WHEN** the person chooses Read on proposal.md
- **THEN** the document is spoken and the word being spoken is highlighted

#### Scenario: Pausing and stopping
- **WHEN** the person chooses Pause, then Resume, then Stop
- **THEN** speech pauses, continues, and ends, and the highlight is removed on Stop

#### Scenario: Changing the speed
- **WHEN** the person chooses 1.5× while a document is being read
- **THEN** the reading continues from the current word at 1.5×

#### Scenario: Picking another document
- **WHEN** the person picks design.md while proposal.md is being read
- **THEN** the reading stops and no word is highlighted

#### Scenario: Leaving the tab
- **WHEN** the person moves to another tab while a document is being read
- **THEN** the reading stops

#### Scenario: The browser cannot speak
- **WHEN** the browser has no speech synthesis
- **THEN** the controls, including Speed, are disabled and nothing fails

### Requirement: The decision shows in the page

`GET /api/issues` and `GET /api/runs` rows SHALL carry `decision`, the current `spec`, `human`, reasons and floors, or `null` when there is none. The Issues reader and the Running card SHALL show it, and the activity feed SHALL describe a `judged` event as "judged: spec {spec}, human {human}".

#### Scenario: A judged change
- **WHEN** #12 has a `judged` event with `human` `merge`
- **THEN** its rows carry that decision and the page shows `merge` with its reason

#### Scenario: No decision
- **WHEN** #12 has an old verdict without a decision
- **THEN** its row has `"decision": null` and the page shows nothing for it

#### Scenario: The feed
- **WHEN** a `judged` event reaches the feed
- **THEN** the line reads "judged: spec no, human merge"
