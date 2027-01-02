# herdr-layout Specification

## Purpose
TBD - created by archiving change ship-herdr-layout. Update Purpose after archive.

## Requirements

### Requirement: fx ships its herdr layout, mod and keys

The plugin SHALL hold `herdr/mods/fx-stack/`, `herdr/layouts/fx.json` and `herdr/keys.json` with only a `layout:fx` section, versioned with fx. The mod's `mod.json` SHALL name the lowest herdr-app version it runs on as `herdr_app`.

#### Scenario: The shipped mod loads
- **WHEN** herdr-app is installed and `herdr-app check` runs on the plugin's `herdr/mods/fx-stack`
- **THEN** it passes

### Requirement: fx herdr install installs them by copying

`fx herdr install` SHALL copy the mod into `mods/fx-stack/` and the layout into `layouts/fx.json` of herdr's folder (`$HERDR_APP_HOME`, by default `~/.config/herdr-app`), never linking them, and SHALL then run `herdr-app check` on the installed mod. It SHALL refuse, saying what to do, when `jq` or `herdr-app` is missing or herdr-app is older than the mod's `herdr_app`. `fx herdr` without a subcommand SHALL print the usage and install nothing.

#### Scenario: First install
- **WHEN** the person runs `fx herdr install` and herdr's folder has no `fx` layout or `fx-stack` mod
- **THEN** both are copied there and `herdr-app check` runs on the mod

#### Scenario: Old herdr-app
- **WHEN** herdr-app is older than the mod's `herdr_app`
- **THEN** `fx herdr install` refuses and says to update herdr, and copies nothing

#### Scenario: No subcommand
- **WHEN** the person runs `fx herdr`
- **THEN** it prints the usage and copies nothing

### Requirement: fx herdr install upgrades without losing the person's edits

`fx herdr install` SHALL compare layouts ignoring what the mod rewrites: `hidden`, `size`, `background` and `border` on nodes whose id starts with `fx-`, and the children of `fx-detail`. It SHALL keep the layout it last installed under `$FX_HOME/herdr/`. An installed layout that matches the shipped one SHALL be left as it is; one that matches the last installed one SHALL be replaced; any other SHALL be left, and `fx herdr install` SHALL exit 3 saying the person changed it, unless run with `--replace`.

#### Scenario: Rerun
- **WHEN** the person runs `fx herdr install` twice, and the mod has hidden a card in between
- **THEN** the second run changes no file

#### Scenario: Upgrade
- **WHEN** the plugin ships a new layout and the installed one is the one fx last installed
- **THEN** `fx herdr install` replaces it

#### Scenario: The person edited the layout
- **WHEN** the installed layout differs from both the shipped and the last installed one
- **THEN** `fx herdr install` exits 3 and leaves it, and `fx herdr install --replace` replaces it

### Requirement: fx herdr install merges the layout's keys

`fx herdr install` SHALL set the `layout:fx` section of herdr's `keys.json` to the shipped one and leave every other section as it was. It SHALL not write the file when the section already matches.

#### Scenario: The person's own keys
- **WHEN** `keys.json` has `global` and `terminal` sections
- **THEN** after `fx herdr install` they are unchanged and `layout:fx` is the shipped section

### Requirement: The mod finds fx's folder

When `FX_HOME` is set, `fx herdr install` SHALL write it into the installed layout as the `fx_home` prop of the `fx-top` block, and the mod SHALL read cost files from there, and from `~/.fx` when it is absent.

#### Scenario: FX_HOME set
- **WHEN** the person runs `fx herdr install` with `FX_HOME=/data/fx`
- **THEN** the installed layout's `fx-top` props have `"fx_home": "/data/fx"`

### Requirement: The mod links the selected agent's issue and pull request
The selected agent's bar SHALL link to its issue, and to the last pull request that closes it when there is one. The mod SHALL ask GitHub for the pull request at most once a minute.

#### Scenario: An issue with a pull request
- **WHEN** the person selects the agent for an issue that a pull request closes
- **THEN** its bar shows "Issue" and "PR #n" links that open them on GitHub

### Requirement: The tab keys step through the space
In the `fx` layout, the tab keys SHALL step from Mission Control through each of the space's agents, shown on the right with the keyboard, then through the space's other tabs, and wrap. Mission Control SHALL stay on the left.

#### Scenario: Back from the first agent
- **WHEN** the keyboard is in the space's first agent and the person presses ⇧⌘[
- **THEN** the keyboard moves to Mission Control

### Requirement: The idle card lists the open issues

The idle card SHALL list the repository's open issues from `fx issues --json`, grouped by fx stage in fx's stage order with issues that have no stage last, each with its number, title and next step, whether or not the shown space has agents. In a local space the mod SHALL run it through the fx script path that `fx herdr install` wrote into the layout, and it SHALL NOT need a `costs.json`. In a remote space, or with a layout that has no such path, it SHALL run it through the `fx` path in `costs.json`. The mod SHALL take the repository's `owner/name`, for the issue links, from the checkout's origin. The mod SHALL run it when the card is first drawn for a space, when the mod reads a `costs.json` for that space with a new `updated_at`, as it does within about 30 seconds of an `fx merge`, and otherwise about once a minute. Clicking an issue SHALL open it on GitHub. The card SHALL be titled "Issues" with the number of open issues, and the title SHALL stay in place while the list scrolls. The agents board SHALL be titled "Agents" with the number of agents that aren't reviewers. While the space has no agents, the card SHALL fill the right-hand panel below the cost card, and until a list arrives, or when there are no open issues, it SHALL show the moon. While the space has agents, the card SHALL sit above the agents board, as tall as its rows up to 240 pixels, and SHALL scroll within itself when the rows don't fit; it SHALL be hidden when there is no list or no open issues.

#### Scenario: A space with no agents
- **WHEN** the shown space has no agents and its repository has open issues
- **THEN** the idle card lists them under their stages with their next steps

#### Scenario: A fresh space with no cost data
- **WHEN** a local space opens in a repository with open issues and no `costs.json`
- **THEN** the idle card lists them on its first fetch, and each links to the repository named by the checkout's origin

#### Scenario: Clicking an issue
- **WHEN** the person clicks an issue in the list
- **THEN** the issue opens on GitHub

#### Scenario: An agent starts
- **WHEN** an agent starts in the space
- **THEN** the idle card stays above the board, no taller than 240 pixels, and the mod keeps running `fx issues --json`

#### Scenario: Telling the cards apart
- **WHEN** the space has agents and open issues
- **THEN** the upper card is titled "Issues" with its count and the board below is titled "Agents" with its count

#### Scenario: More issues than fit
- **WHEN** the space has agents and the issue list is taller than 240 pixels
- **THEN** the card is 240 pixels tall and the person can scroll within it to the remaining issues

#### Scenario: An issue is merged
- **WHEN** an issue in the shown space's repository is merged with `fx merge`
- **THEN** within about 30 seconds the idle card runs `fx issues --json` again and no longer lists the merged issue

### Requirement: The idle card asks Mission Control to triage or start an issue

When an issue's next step names `fx:triage <n>` or `fx:go <n>` and the space's first tab runs an agent, its row SHALL have a Triage or Go button. The button SHALL send that skill to the agent, as `/fx:go <n>` to Claude Code, `$fx:go <n>` to Codex and `fx:go <n>` to any other agent, and move the keyboard to it. A row SHALL have no button when the first tab runs no agent.

#### Scenario: Starting an issue
- **WHEN** Claude Code runs in Mission Control and the person clicks Go on an issue whose next step is `fx:go 318`
- **THEN** Mission Control receives `/fx:go 318` and gets the keyboard

#### Scenario: No agent in Mission Control
- **WHEN** the space's first tab runs a shell
- **THEN** no row has a Triage or Go button

### Requirement: A space can turn fx off

The `fx` layout's title bar SHALL have a panel button, shown bright in a space that uses fx and dim in a plain space. Clicking it SHALL turn fx off for the shown space only, and clicking it again SHALL turn fx back on. The choice SHALL be kept per space across restarts of herdr. A space SHALL use fx until the person turns it off.

#### Scenario: Turning fx off
- **WHEN** the person clicks the panel button in a space that uses fx
- **THEN** that space becomes plain and every other space keeps fx

#### Scenario: Turning fx back on
- **WHEN** the person clicks the panel button in a plain space
- **THEN** the space shows Mission Control and the right-hand panel again

#### Scenario: After a restart
- **WHEN** the person turned fx off in a space and restarts herdr
- **THEN** the space is still plain

### Requirement: A plain space is an ordinary Herdr space

In a plain space, the layout SHALL hide the right-hand panel and show the selected tab across the whole width. The title bar SHALL show the space's name, the new-tab button and the panel button, and no Mission Control title or zoom button. The title bar SHALL also show a chip for each of the space's tabs, after the space's name. Selecting any tab, including one that runs an fx agent, SHALL show it. The tab keys SHALL show the previous and next tab, and the zoom key SHALL do nothing. The mod SHALL not read costs or run `fx issues --json` for a plain space.

#### Scenario: Selecting a plain space
- **WHEN** the person selects a plain space
- **THEN** the right-hand panel is hidden and its selected tab fills the work area

#### Scenario: Selecting an fx space after a plain one
- **WHEN** the person selects a space that uses fx after a plain one
- **THEN** that space's Mission Control and right-hand panel are shown as before

#### Scenario: An agent's tab in a plain space
- **WHEN** the person selects a tab running an fx agent in a plain space
- **THEN** that tab is shown and the keyboard goes to it

#### Scenario: Tab keys in a plain space
- **WHEN** the person presses ⇧⌘] in a plain space
- **THEN** the next tab is shown

### Requirement: The title bar shows the person's own tabs

In a space that uses fx, the title bar SHALL show a chip for the space's first tab, named as Herdr names it, then a chip for each tab that runs no fx agent. The chip of the active tab SHALL show as selected. Clicking a chip SHALL show that tab.

#### Scenario: A tab of your own
- **WHEN** the person makes a new tab in a space that uses fx
- **THEN** its chip shows just after the first tab's chip in the title bar

#### Scenario: The first tab's name
- **WHEN** the person renames the space's first tab to "main"
- **THEN** the title bar's first chip says "main"

#### Scenario: Selecting the first tab
- **WHEN** a tab of the person's own is shown and the person clicks the first tab's chip
- **THEN** the first tab is shown and its chip is selected

### Requirement: The agent list shows each issue's title

`fx go` SHALL label the change agent's terminal with the issue's GitHub title, as `fx.title`. The agent list, the agent cards and the selected agent's header SHALL show, after the issue number of a change agent or its reviewer, the `fx.title` of that issue's live change agent. When that agent has no `fx.title`, as one started by an older fx, they SHALL show its terminal title, as before.

#### Scenario: Two agents started with fx go
- **WHEN** the person starts #357 and #359 with `fx go` and the Claude launcher
- **THEN** each entry shows its issue's GitHub title after its number, not "fx"

#### Scenario: An agent started by an older fx
- **WHEN** a change agent's terminal has no `fx.title` label
- **THEN** its entry shows its terminal title without the trailing issue number

### Requirement: The title bar carries the space's colour

The `fx` layout's title bar SHALL show the shown space's square and name together in a rounded badge, in fx spaces and plain spaces. The badge's background SHALL be the space's colour at 38% opacity over the title bar's background, the square SHALL be in the space's colour, and the name SHALL be in the normal foreground colour. The title bar SHALL have no line in the space's colour along its bottom edge, and its background and buttons SHALL not change colour.

#### Scenario: Switching spaces
- **WHEN** the person selects a space whose colour differs from the one shown
- **THEN** the badge's tint and square take the newly selected space's colour

#### Scenario: Changing the space's colour
- **WHEN** the person changes the shown space's colour in the sidebar
- **THEN** the badge's tint and square take the new colour without a restart
