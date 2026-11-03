## MODIFIED Requirements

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
