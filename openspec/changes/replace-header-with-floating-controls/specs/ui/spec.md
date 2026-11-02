## ADDED Requirements

### Requirement: Floating controls replace the header

The page SHALL have no header row. The mark and the Issues/Agents switch, with the needs-you badge on Agents, SHALL float 16px from the top left of both views. The page's tools (Terminal, Activity and the theme) SHALL live in the project menu on the mark, not in a group of their own. The command bar SHALL have no control on the page. Each group SHALL be 32px tall with 26px buttons, a `--card` fill, an `--input` border, radius 8 and the small shadow; the selected option inside a group SHALL be `--muted` with an `--input` inset outline. The content of each view SHALL start 64px from the top, so that nothing sits under the groups.

#### Scenario: Both views
- **WHEN** the person switches between Issues and Agents
- **THEN** the mark and switch stay in place; the Backlog heading and the floor's Running card start 64px from the top, under them, and the reader's title and the Running heading start 16px from the top


### Requirement: The project popover links to the repository

Clicking the mark SHALL open the project menu under it: the repo name, the checkout's branch and path as `{branch} · {path}` (the home directory shown as `~`), then Terminal (with its shortcut and a dot while the shell has output not yet seen), Activity (with its shortcut and a count of new events), the theme toggle, then Open on GitHub. Choosing Terminal or Activity SHALL close the menu. While there are new events or unseen shell output, the mark SHALL carry a dot, and a new event SHALL play the mark's motion. `GET /api/project` SHALL return `{ repo, branch, path }`, and the page SHALL call it only when the popover opens. For a repo named `owner/name` the link SHALL go to `https://github.com/owner/name`; for `host/owner/name` to `https://host/owner/name`. The link SHALL open in a new tab without giving the new page access to the opener and SHALL be reachable by keyboard with a visible focus style. When the repo name is empty or does not have two or three segments, the popover SHALL show no link. Esc or a click outside SHALL close it. The mark's motion SHALL play when the pointer moves onto the mark.

#### Scenario: A github.com repo
- **WHEN** the repo is `galpin/factory` on branch `main` at `~/r/factory` and the person clicks the mark
- **THEN** the popover shows `galpin/factory`, `main · ~/r/factory` and Open on GitHub, which goes to `https://github.com/galpin/factory` in a new tab

#### Scenario: A repo on another host
- **WHEN** the repo is `git.example.com/acme/widgets`
- **THEN** Open on GitHub goes to `https://git.example.com/acme/widgets`

#### Scenario: No usable repo name
- **WHEN** the repo name is empty
- **THEN** the popover shows no link

### Requirement: The command bar

`⌘K` and the `N` key, which SHALL NOT fire while typing, SHALL open the command bar, a 560px card 16px from the top centre, over a dimmed page. Closed, the bar SHALL leave nothing on the page. The bar SHALL have one field. With text in it, its first row SHALL read "Add ‘{text}’" with ↵, and Enter on non-blank text SHALL split it into a title and body as `fx add` does, post to `/api/issues`, then post to `/api/issues/:n/triage`, clear the field and keep the bar open. A row "Explore ‘{text}’" SHALL follow it while the field has text. Esc or a click outside SHALL close the bar. Under the rows the bar SHALL list the issues added since it opened, each with its number and title and "Triaging…" until the verdict lands, then the triager's title and its kind or stage. A failed add or triage SHALL show its error on that row. The list SHALL live only in the page.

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

## MODIFIED Requirements

### Requirement: The Terminal modal

The project menu SHALL have a Terminal item, and `Ctrl` + `` ` `` SHALL toggle it, including while the terminal has focus without sending the chord to the shell. Open, it SHALL show the project shell in the `Terminal` component as a modal card centred over a darkened page, the same size as Explore and the workspace, over the Issues view, the Agents view and an open workspace, without moving or resizing them. Closing it, from the toggle, the shortcut or its close button, SHALL leave the shell running, and reopening SHALL show its output. When the shell ends, the pane SHALL say so and offer a New shell. While the drawer is closed after having been opened, output from the shell SHALL show a dot on the toggle, and opening the drawer SHALL clear it. `Esc` SHALL close the drawer, including while the terminal has focus, without sending it to the shell. The shortcut SHALL be listed in the design keymap.

#### Scenario: Work in the drawer on another view
- **WHEN** the person switches to Agents, opens the drawer, runs `just check` and closes it
- **THEN** the command keeps running, a dot shows when it prints, and reopening clears the dot and shows the output

#### Scenario: The workspace's terminal is unchanged
- **WHEN** a workspace is open on a change and its Terminal tab is shown
- **THEN** it is a shell in that change's worktree, separate from the drawer's

### Requirement: The Explore workspace

The Explore workspace SHALL poll `GET /api/issues/{n}/explore` every second while `busy` and every five seconds otherwise. Its header SHALL show the issue link and title, "Exploring", "explorer · {model} · ${usd}", and Close. **File and triage N issues** (N the Next drafts) SHALL sit at the foot of the Breakdown panel, not in the header; it SHALL call `POST /api/issues/{n}/explore/file`, and SHALL be disabled while `busy`. Its tabs SHALL be Chat, Outline and Terminal; Terminal SHALL be the project shell and start the first time it shows. The Breakdown panel SHALL mark a pending edited sub-issue "edited" and strike through a pending removed one. A filed sub-issue that is not waiting SHALL show its state and no way to change it.

#### Scenario: Filing
- **WHEN** a person presses File and triage 3 issues
- **THEN** `POST /api/issues/{n}/explore/file` is called and the chat shows the working dot until `busy` ends

#### Scenario: File and triage is in the Breakdown
- **WHEN** the Explore workspace shows the Chat tab
- **THEN** File and triage is at the foot of the Breakdown panel and the header holds no button but Close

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

### Requirement: Approving in the workspace collapses it

Clicking Approve in the workspace footer SHALL send the approval and SHALL collapse the workspace to the panel at once, as the collapse button does, without waiting for the approval to finish. Other footer actions SHALL not collapse the workspace on account of this requirement.

#### Scenario: Approving from the workspace

- **WHEN** a run waits at `Approve?` and the user clicks Approve in the workspace footer
- **THEN** the approval is sent and the workspace collapses to the panel immediately

#### Scenario: Going on from the workspace

- **WHEN** the user clicks Go on in the workspace footer
- **THEN** the decision is sent and the workspace stays open

## REMOVED Requirements

### Requirement: The header links to the repository
**Reason**: The header is gone; the repo name moves into the project popover.
**Migration**: See "The project popover links to the repository".

### Requirement: The add bar
**Reason**: The add bar becomes the command bar.
**Migration**: See "The command bar"; adding, the Explore row and the added list are unchanged.
