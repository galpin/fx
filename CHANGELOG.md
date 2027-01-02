# Changelog

Notable changes to fx, newest first. The layout follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## Unreleased

### Added

- In the herdr layout, the panel button in the title bar turns fx off for one space. A plain space hides the right-hand panel and works as an ordinary herdr space; turning fx back on brings its Mission Control back.

### Changed

- In the herdr layout, the space's name and coloured dot sit in a rounded badge tinted with the space's colour, so you can tell which space you are in.
- In the herdr layout, the tabs you make show just after Mission Control in the title bar, instead of at its far right.
- In the herdr layout, the title bar shows the first tab by its herdr name instead of "Mission Control".
- In the herdr layout, the open issues stay listed above the agents while they build, under an Issues title, up to about eight rows and scrolling past that; the agents get an Agents title.
- In the herdr layout, a space with no agents stops listing an issue within about 30 seconds of its merge, instead of up to a minute later.

### Fixed

- In the herdr layout, a new space lists its repository's open issues before `fx:costs` or a merge has written any cost data. Run `fx:herdr` again to get this.
- In the herdr layout, an agent started by `fx go` shows its issue's title next to its number, instead of "fx".
- `fx merge` no longer pastes its merge notice into the agent that started a change when that agent is in another herdr space.

## 0.10.0 - 2026-12-23

### Added

- fx ships its herdr layout and `fx-stack` mod. `fx:herdr` installs or upgrades them in herdr's folder by copying, and asks before replacing a layout you changed. `fx:check` says when the layout is missing or out of date, and `fx:init` offers to install it.
- In the herdr layout, the selected agent's bar links to its issue and pull request. The tab keys step through Mission Control, the space's agents and the space's other tabs. `costs.json` gains a `version`, and the mod says "update fx" when fx is newer than it.
- `fx issues --json` prints the issues list as JSON.
- In the herdr layout, a space with no agents lists its repository's open issues by stage, with each one's next step. Clicking an issue opens it on GitHub. The Triage and Go buttons ask Mission Control's agent to run that skill.

## 0.9.0 - 2026-12-22

### Added

- `fx:costs` writes `costs.json` beside `costs.html`, with each merged change's cost in dollars by stage, for programs such as a herdr cost widget. `fx:merge` rewrites both files after it records the cost, and `fx costs --live` prints the cost so far of each issue in progress as JSON.

## 0.8.0 - 2026-12-20

### Added

- Tell a change agent "hold the review" to iterate with it without a review after every round. It commits and pushes but doesn't ask for a review. A verdict that arrives meanwhile waits until you tell it "review it now".

### Changed

- The `fx:costs` page names the models each stage of a merged change used beside its dollars, such as `$8.85 (claude-fable-5-2, claude-opus-5-5)`.

### Fixed

- An issue whose Codex agent ran with `--approve-for-me` no longer shows its cost as incomplete. fx prices `codex-auto-review`, the free model of Codex's guardian subagent, at $0 and still counts its tokens.
- `fx:merge` and `fx:drop`, run in a Codex agent's session on macOS, now stop the agents and remove the worktree and local branch. In herdr, that cleanup and the handover to a build agent now run in a herdr terminal of their own, so ending the agent's session can't stop them. The cleanup's output goes to `fx-remove-<issue>.log` in the repository's git folder.

## 0.7.0 - 2026-12-19

### Added

- `fx:go <issue> --openspec` or `--poteto` chooses how the change agent works, and `git config fx.mode openspec|poteto` sets the default. OpenSpec mode writes a proposal and waits for your approval, and needs an `openspec` folder. Poteto mode follows pstack's `poteto-mode` skill and builds without a proposal or approval. With neither, the `openspec` folder decides, as before. `fx:check` lists `poteto-mode` when `fx.mode` is `poteto`.
- `fx:costs` writes one HTML page with what each merged change in the repository cost for Proposal, Build and Review, and their totals, and opens it in the browser. The page is kept in fx's home folder, not the repository. It reads the cost comment `fx:merge` posts on each issue, which now carries its exact figures as JSON in its `<!-- fx:cost … -->` marker. A merged issue with no such comment gets one when its agents' session records are still on disk. `fx:costs` needs `jq`.

### Fixed

- A review is recorded against the commit `fx:review` sent the reviewer, not the branch's head when the verdict is handed in. A verdict for a commit the change has moved past is posted on the pull request and changes nothing else: it doesn't mark the newer commit `ready to merge`, and its findings don't go to the change agent. Before, a clean review of an older commit could let a newer one merge.
- `fx:merge` can be run again after GitHub refuses a merge. A clean review still counts when the only commits after it are fx's own `chore(spec): archive …` commits, which change nothing outside `openspec/`. Before, that archive commit meant another review or `--skip-checks`.

## 0.6.0 - 2026-12-13

### Added

- `git config fx.proposeAgent <agent>` and `git config fx.buildAgent <agent>` choose the agent that proposes a change and the agent that builds it, in a repository that uses OpenSpec. Each falls back to `fx.agent`. When they differ, the build agent starts in a fresh session once you approve the proposal, with the proposal and the issue as its prompt, and the proposing agent's session ends. To choose a model, name an agent whose `fx.agents.<agent>` command sets it.
- `fx:issues` shows a `COST` column with what each issue's agents have spent so far, in US dollars and tokens. `fx:merge` comments on the issue with its cost by stage (proposal, build, review), agent and model. fx reads both from the session records Claude Code, Codex and pi keep for the issue's worktree. It prices Claude Code's and Codex's tokens from LiteLLM's public price list, fetched with `gh` once a day, and uses pi's own figure. Cost tracking needs `jq`.

## 0.5.0 - 2026-11-29

### Changed

- fx's labels drop the `fx: ` prefix: `ready`, `building`, `needs you` and so on. Run `fx:init` to rename a repository's existing `fx:` labels. Where a label with the new name exists, fx adopts it, moving the issues onto it and deleting the `fx:` label.

## 0.4.0 - 2026-11-29

### Added

- `fx:check` shows a `pi` column when pi is on PATH, saying whether pi has each skill fx needs.
- `fx:check` warns when pi lacks `rpiv-ask-user-question` or `pi-herdr-ask-user-bridge`. Without them, a pi agent waiting on a question doesn't show as blocked in herdr.
- Triage, the change agent and the reviewer download an issue's attachments, such as screenshots, with `gh api` and look at them, in private repositories too.

### Changed

- The repository is now galpin/fx, and its marketplace is `fx`: reinstall with `/plugin marketplace add galpin/fx` and `/plugin install fx@fx`, or as the README says for Codex and pi. Worktrees move from `~/.factory` to `~/.fx`, and `FX_HOME` replaces `FACTORY_HOME`, so merge or drop open changes before upgrading.
- OpenSpec is optional: fx uses it only in a repository with an `openspec` folder. Without one, the change agent builds without a proposal, triage and review write `spec: n/a`, and `fx:check` doesn't need OpenSpec.
- fx's skills answer in Markdown, with Markdown tables for `fx:issues` and `fx:check`, and `fx:issues` shows full titles, in its last column.

### Fixed

- fx finds an issue's agents in herdr by their labels, not by name, so two repositories with matching names, such as `galpin/factory` and `someone/factory`, no longer share agents. fx can't find agents started by an older version; close them in herdr and run `fx:go` again.

## 0.3.0 - 2026-11-28

### Added

- `pi install git:github.com/galpin/factory` installs fx's skills in [pi](https://pi.dev).
- `fx:go` and `fx:review` know how to start [pi](https://pi.dev) with `--agent pi`, without `git config fx.agents.pi`.

### Changed

- In herdr, asking `fx:review` again while the last reviewer is still open sends it the new commit, and it re-reviews: it checks that its findings were fixed, reads what changed since and runs the checks again. Before, fx refused with `already being reviewed`.
- When an issue needs information, `fx:triage` and `fx:new` ask you its questions with the agent's ask tool, or in plain text without one. They post your answers on the issue and triage it again. `fx:triage` on a `needs info` issue asks its unanswered questions first, and `fx:issues` shows `fx:triage <n>` as its next step.
- A clean review tells the issue's change agent, so you hear in that chat that it can be merged with `fx:merge`.
- Inside herdr, when a change agent merges with `fx:merge`, the session that started it with `fx:go` hears `#<n> merged as <subject>`, if it is still open.
- `fx:merge` merges with the commit message it writes, without asking you to confirm it first.

### Fixed

- fx runs in macOS's own bash 3.2 again. In 0.2.0, `fx.sh` didn't parse in it.

## 0.2.0 - 2026-11-28

### Added

- fx is a plugin for Claude Code and Codex, installed from this repository's marketplace, with a skill per action: `fx:init`, `fx:check`, `fx:new`, `fx:triage`, `fx:go`, `fx:issues`, `fx:open`, `fx:review`, `fx:merge`, `fx:drop` and `fx:close`.
- `fx:go` starts each issue in its own worktree with an agent that proposes, builds and tidies the change, then asks for an independent review with `fx:review`. Inside herdr each agent gets its own tab; elsewhere fx prints the command to start it, for PowerShell on Windows and bash elsewhere.
- `fx:go 43 --yolo` skips the proposal and your approval for a change too small to need them, and labels the issue `fx: yolo`; the review and the merge still apply.
- `fx:review` has a fresh agent review the change in a fixed order: checks, OpenSpec, ponytail-review, comments, prose, the app, and how much human review it needs. `fx:merge` merges only after a clean review of the pull request's current commit.
- `fx:merge` takes `--skip-checks` when you ask to merge despite failed or unfinished checks or a review that isn't clean and current, such as when CI can't run. It still archives the proposal, labels the issue and removes the change.

### Changed

- The change agent asks you its questions with its agent's ask tool, such as `AskUserQuestion` in Claude Code, and in plain text when it has none.
- In herdr, `fx:review` starts the reviewer under the issue's change agent when that agent is running, instead of in a new tab. Closing the agent's tab doesn't end the review.
- `fx:merge` fast-forwards your local base branch to `origin` after merging, and tells you to run `git pull` when it can't.
- The change agent runs `fx:merge` when you ask it to, after a clean review. It still never merges on its own.

### Removed

- The `fx` command, its web UI (`fx ui`), its bundled skills and roles, and its evals. The last version with them is in the git history before this release.
