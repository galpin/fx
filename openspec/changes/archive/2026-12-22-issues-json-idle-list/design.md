## Context

`issues()` in `fx.sh` reads `gh issue list`, `issue_costs` and the agents or changes, works out each row's next step with `next_step`, and prints a table. The fx-stack mod draws the idle card (`fx-idle-card`, props `idle`) when the space has no agents, and already runs `fx costs --live` through `data.fx` from `costs.json`.

## Decisions

- **One loop, two printers.** `issues()` keeps building each row as it does; with `--json` it writes the row's fields separated by the unit separator and pipes them through `jq -Rn` into an array, instead of `printf`ing the table. The footnotes (agents' terminals, missing `jq`) are table-only. `jq` is required for `--json`: an empty `[]` without it would read as "no open issues".
- **The idle block refreshes itself.** The idle block's own view starts a 60 s timer in `init` and also refreshes on render when it has no list for the shown space's folder. Each refresh first checks that the shown space has no agents (`others(space)` is empty) and the window is visible, so a hidden card that keeps running does no work. A busy flag stops overlapping runs, as `liveBusy` does.
- **fx's path from `costs.json`.** The refresh reads `costs.json` from `costDir(space)` for `fx` and `repository`, as `refreshCost` does. A repository with no `costs.json` yet keeps the moon. The list is kept in shared state keyed by folder, like `fxLive`.
- **Grouping.** The stages the issues have, in `fx.sh`'s `STAGES` order, with a stage the mod doesn't know before issues with no stage; the heading for "needs you" issues stays inside the stage, with the row's dot in red. No new colours: headings use the board's lane-head style.
- **Triage and Go.** The button comes from the next step `fx issues` prints, so it stays worked out in one place. It runs `hc send <terminal> <text>`, which pastes into Mission Control's terminal and presses enter, and only when herdr reports an agent there, so a shell never gets `fx:go` typed into it. The skill's sigil depends on the agent's `app`.
- **Click.** `exec("open", ["https://github.com/<repository>/issues/<n>"])`, as the repository link does.

## Risks / Trade-offs

- `fx issues` reads session records for costs, so it takes seconds → once a minute, with a 60 s timeout and the busy flag.
- `open` is macOS's; the mod already relies on it for its links.
