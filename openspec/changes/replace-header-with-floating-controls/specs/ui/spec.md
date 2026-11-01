## ADDED Requirements

### Requirement: Floating controls replace the header

The page SHALL have no header row. Three groups SHALL float over both views, 16px from the top: at the left the mark and the Issues/Agents switch, with the needs-you badge on Agents; at the centre the command field; at the right the tools group with the Terminal toggle, the Activity toggle, a divider and the theme toggle. Each group SHALL be 32px tall with 26px buttons, a `--card` fill, an `--input` border, radius 8 and the small shadow; the selected option inside a group SHALL be `--muted` with an `--input` inset outline. The content of each view SHALL start 64px from the top, so that nothing sits under the groups. Below 900px wide the command field SHALL show only its **+** icon.

#### Scenario: Both views
- **WHEN** the person switches between Issues and Agents
- **THEN** the three groups stay in place, and the Backlog heading, the Running heading, the reader's title and the floor's Running card start 64px from the top

#### Scenario: A narrow window
- **WHEN** the window is 800px wide
- **THEN** the command field shows only **+**, and the groups do not overlap

### Requirement: The project popover links to the repository

Clicking the mark SHALL open a popover under it with the repo name, the checkout's branch and path as `{branch} · {path}` (the home directory shown as `~`), and Open on GitHub. `GET /api/project` SHALL return `{ repo, branch, path }`, and the page SHALL call it only when the popover opens. For a repo named `owner/name` the link SHALL go to `https://github.com/owner/name`; for `host/owner/name` to `https://host/owner/name`. The link SHALL open in a new tab without giving the new page access to the opener and SHALL be reachable by keyboard with a visible focus style. When the repo name is empty or does not have two or three segments, the popover SHALL show no link. Esc or a click outside SHALL close it. The mark's motion SHALL play when the pointer moves onto the mark.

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

The command field SHALL be a 400px button at the top centre reading "Add an idea" with `⌘K`. The field, the `N` key and `⌘K`, none of which SHALL fire while typing, SHALL open the command bar in its place, 560px wide, over a dimmed page. The bar SHALL have one field. With text in it, its first row SHALL read "Add ‘{text}’" with ↵, and Enter on non-blank text SHALL split it into a title and body as `fx add` does, post to `/api/issues`, then post to `/api/issues/:n/triage`, clear the field and keep the bar open. A row "Explore ‘{text}’" SHALL follow it while the field has text. Esc or a click outside SHALL close the bar. Under the rows the bar SHALL list the issues added since it opened, each with its number and title and "Triaging…" until the verdict lands, then the triager's title and its kind or stage. A failed add or triage SHALL show its error on that row. The list SHALL live only in the page.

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

The command bar, the Terminal modal and confirmation dialogs SHALL show over a `bg-background/60` fill that covers the whole page, the floating groups included. The agent panel, the workspace and Activity SHALL not dim the page.

#### Scenario: The command bar dims
- **WHEN** the command bar opens on the Agents view
- **THEN** the floor and the groups are dimmed and the bar is not

#### Scenario: The agent panel does not dim
- **WHEN** the agent panel is open
- **THEN** the floor is not dimmed and the needs-you pulse still shows

### Requirement: Activity in the right-hand column

Activity SHALL be a 340px card under the tools group in the right-hand column, from 56px below the top to 16px above the bottom, over the view without resizing it. It SHALL slide in from the right and out the same way. Opening Activity SHALL close the agent panel, and opening the agent panel SHALL close Activity.

#### Scenario: One at a time
- **WHEN** Activity is open on the Agents view and the person clicks a change on the floor
- **THEN** Activity closes and the change's agent panel opens in its place

## MODIFIED Requirements

### Requirement: The Terminal modal

The tools group SHALL have a Terminal toggle, and `Ctrl` + `` ` `` SHALL toggle it, including while the terminal has focus without sending the chord to the shell. Open, it SHALL show the project shell in the `Terminal` component as a modal card over a dimmed page, below the floating groups with 16px gutters, over the Issues view, the Agents view and an open workspace, without moving or resizing them. Closing it, from the toggle, the shortcut or its close button, SHALL leave the shell running, and reopening SHALL show its output. When the shell ends, the pane SHALL say so and offer a New shell. While the drawer is closed after having been opened, output from the shell SHALL show a dot on the toggle, and opening the drawer SHALL clear it. `Esc` SHALL close the drawer, including while the terminal has focus, without sending it to the shell. The shortcut SHALL be listed in the design keymap.

#### Scenario: Work in the drawer on another view
- **WHEN** the person switches to Agents, opens the drawer, runs `just check` and closes it
- **THEN** the command keeps running, a dot shows when it prints, and reopening clears the dot and shows the output

#### Scenario: The workspace's terminal is unchanged
- **WHEN** a workspace is open on a change and its Terminal tab is shown
- **THEN** it is a shell in that change's worktree, separate from the drawer's

## REMOVED Requirements

### Requirement: The header links to the repository
**Reason**: The header is gone; the repo name moves into the project popover.
**Migration**: See "The project popover links to the repository".

### Requirement: The add bar
**Reason**: The add bar becomes the command bar.
**Migration**: See "The command bar"; adding, the Explore row and the added list are unchanged.
