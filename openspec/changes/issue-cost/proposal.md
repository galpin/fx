## Why

The person can't see what an issue cost. fx starts a change agent and one or more reviewers for each issue, but they run interactively and fx never sees their usage. The earlier `fx` binary had `fx costs`; it went with the binary.

Each agent already records its usage on disk, by the folder it ran in, and each issue has its own worktree. So fx can read an issue's cost from those records without a ledger of its own and without asking agents to report anything.

## What Changes

- fx works out an issue's cost from the session records Claude Code, Codex and pi keep for the issue's worktree: tokens and US dollars for each session, with its model.
- pi records dollars itself, and fx uses its figure. Claude Code and Codex record only tokens, so fx prices them from LiteLLM's public list of prices per model, which it downloads with `gh api` and keeps under `~/.fx`, refreshing it once a day. fx ships no prices of its own. A model the list doesn't have, or any model when the list can't be had, shows its tokens and no dollars.
- `fx:issues` gains a `COST` column: dollars and total tokens for each open issue that has a worktree, such as `$4.12 1.3M`.
- `fx:merge` posts one comment on the issue after the merge, with a row per stage, agent and model (tokens, dollars) and the total. The stages are Proposal, Build and Review. A reviewer's sessions are Review, known from a marker fx puts in the first prompt of each agent it starts, `<!-- fx:agent role=review -->` or `role=change`. Other sessions are split at the time the person approved the proposal, which GitHub records as the issue being labelled `building` after `proposed`: usage before it is Proposal, usage after it Build. A change with no proposal has no Proposal row. Fixes made after a review count as Build. Failing to work out the cost never stops a merge.
- Cost needs `jq`, which fx already uses for agents' states. Without it the column stays empty and the merge says the cost wasn't recorded.

The merge record is a comment on the issue rather than a line in the merge commit. A row per session doesn't fit a commit message, the cost says nothing about the code, and the comment can be posted after the merge succeeds.

Not in this change: a `fx:costs` command, the cost of a dropped change, an override for prices, and stages in `fx:issues`, which shows the total only. Every session run in the worktree counts, including one the person opened there by hand.

## Capabilities

### New Capabilities

- `issue-cost`: what fx counts as an issue's cost, where it reads it from, and where the person sees it.

## Impact

- `plugin/scripts/cost.sh`, new and sourced by `fx.sh`: reading the records, the prices, the column's text and the comment.
- `plugin/scripts/fx.sh`: the marker in both first prompts, the `COST` column in `issues`, the call in `merge`.
- `AGENTS.md` and `.github/workflows/test.yml`: `cost.sh` in the layout and in shellcheck's list.
- `tests/fx.test.sh`, with session records for each agent as fixtures; `tests/fakes/gh` serves a small price list.
- `plugin/skills/issues/SKILL.md`, `plugin/skills/merge/SKILL.md`, `README.md`, `CHANGELOG.md`, `tests/sandbox/README.md`.
