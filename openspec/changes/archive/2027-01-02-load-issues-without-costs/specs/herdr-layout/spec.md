## MODIFIED Requirements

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
