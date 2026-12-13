## Context

`start_agent` hands an interactive agent to herdr, or prints its command, and never sees the agent again. What the three agents leave behind, checked on this machine against Claude Code, codex-cli 0.162.0 and pi 1.6.1:

| Agent | Where | Found by | Usage | Dollars |
| --- | --- | --- | --- | --- |
| Claude Code | `~/.claude/projects/<path with every non-alphanumeric as ->/*.jsonl` | the folder's name | `usage` and `model` on each assistant message; a message is written up to three times as it streams | none |
| Codex | `~/.codex/sessions/<y>/<m>/<d>/rollout-*.jsonl` | `cwd` in the first line, `session_meta` | a running total in each `token_count` event; the model in `turn_context` | none |
| pi | `~/.pi/agent/sessions/<path>/*.jsonl` | `cwd` in the first line | `usage` with `provider` and `model` on each assistant message | `usage.cost.total` |

The change agent and the reviewers all run in the issue's worktree, `<FX_HOME>/<owner>__<repo>/worktrees/<issue>`, so the worktree's path picks out the issue's sessions in all three.

## Goals / Non-Goals

**Goals:**

- Tokens and US dollars for each session of an issue, with its model, for Claude Code, Codex and pi.
- A `COST` column in `fx:issues` and a comment on the issue at merge.

**Non-Goals:**

- A ledger of fx's own, or agents reporting their own cost.
- A `fx:costs` command, cost for dropped changes, or an override for prices.
- Prices kept in fx. The person turned down a table shipped with the plugin.
- Stages in `fx:issues`. It shows an issue's total, and so needs no label history.
- A stage of its own for fixes after a review. They count as Build.

## Decisions

**Read the agents' records; keep nothing.** A ledger needs something to write to it, and fx isn't running when an agent finishes. The records are already there and survive `merge` removing the worktree. The alternative, asking each agent to report its cost when done, depends on the agent remembering and on it knowing its own cost, which Codex doesn't.

**Match sessions by the worktree's path, not by fx's labels in herdr.** It works outside herdr, after an agent's terminal is gone, and for an agent defined with `fx.agents.<name>` that runs one of the three. It also counts a session the person opens in the worktree by hand, which is still spent on the issue.

**One `cost <worktree> [approved at]` function printing a line per stage, agent and model:** `<stage> TAB <agent> TAB <model> TAB <tokens in> TAB <tokens out> TAB <dollars or empty>`. `issues` sums the lines; `merge` formats them as a table. Tokens in include cached ones.

**Stages from a marker and one timestamp.** `prompt` and `review_prompt` end with a line `<!-- fx:agent role=change -->` or `<!-- fx:agent role=review -->`, as fx already marks the issues and comments it writes. A session with a message from the person that ends with the `role=review` marker is Review. It need not be the first: Codex records the project's `AGENTS.md` as a message before the prompt. A tool's output that happens to hold the marker doesn't count. Matching the prompt's opening words was the alternative; it would break without notice when someone rewords the prompt. Every other session, the change agent's or one the person opened by hand, is split by time: each usage record has a timestamp, and usage before the approval is Proposal, the rest Build. The approval is the first time the issue was labelled `building` after being labelled `proposed`, read by `merge` from `gh api repos/<owner>/<repo>/issues/<n>/events`. `go` labels the issue `building` when it starts, so the first `building` alone isn't the approval. With no such event, as for a yolo or `spec: no` change, or when the events can't be read, everything that isn't Review is Build. Timestamps are UTC in ISO form in all three stores and in GitHub's events, so they compare as text. Keeping the times of `fx.sh stage` calls in a file was the alternative; GitHub already has them.

- Claude Code: every `*.jsonl` under the project folder, so subagents' files count; assistant messages, one per message id. `jq` runs once for each file, because it stops at a line it can't read and an agent at work leaves its last line half written.
- Codex: each `token_usage_record`, which has one response's usage and its time, with the model of the `turn_context` before it. Its input tokens include cached ones, which fx takes out before pricing.
- Codex and pi: `grep` first picks the session files that name the worktree's folder at all, so `jq` reads only those and checks the folder exactly.
- pi: the sum of each assistant message's usage and `cost.total`.

Each store's folder follows the agent's own variable when set (`CLAUDE_CONFIG_DIR`, `CODEX_HOME`, pi's equivalent, to be confirmed while building), which also lets the tests point them at fixtures.

**Prices from LiteLLM's list, fetched and kept.** Claude Code and Codex record no dollars, so a price per model has to come from somewhere. fx gets `model_prices_and_context_window.json` from the `BerriAI/litellm` repository with `gh api`, which needs no tool fx doesn't already use, and keeps it at `<FX_HOME>/prices.json`. It fetches again when the copy is more than a day old; when a fetch fails it uses the copy it has, and with no copy it gives tokens only. The list has a price per token for input, cached input, cache writes and output, keyed by the model's name as the agents record it; fx keeps only those prices, which takes the copy from 5.6 MB to about 1 MB. Claude Code keeps most cache writes for an hour, which the list prices higher than five-minute ones, and its records say which is which, so fx prices each at its own rate. It is the list `ccusage` uses. The alternatives were a table in the plugin, which the person turned down and which goes stale between releases; prices set by hand in `git config`, which give no dollars until someone sets them; and no prices, which leaves Claude Code and Codex without dollars. pi's own figure is used as recorded.

The dollars are what the tokens would cost through the API. On a subscription the person pays nothing extra, and the comment says "at API prices" so the figure isn't read as a bill.

**`jq` is required for cost.** The records are JSON lines with nested usage; reading them with `grep` and `awk` would be fragile. `issues` already needs `jq` for agents' states.

**A comment on the issue, posted after `gh pr merge` succeeds and before `remove_change`.** Marked `<!-- fx:cost -->`. It is best effort: any failure prints one line and the merge carries on.

**`issues` computes cost only for issues with a worktree,** found from the `fx/<n>-…` branches it already lists, so the usual case reads a handful of folders.

## Risks / Trade-offs

- An agent changes its record format → that agent's sessions show no cost; nothing else breaks. The fixtures in the tests record the formats fx reads.
- The price list is someone else's → a wrong or missing price there is a wrong or missing dollar figure here; tokens stay right. A model is looked up by its exact name, so one the list names differently shows tokens only.
- The first `fx:issues` or `fx:merge` of a day downloads 5.6 MB → a second or two slower, and offline it falls back to the last copy.
- The request goes to GitHub with the person's `gh` token, as fx's other requests do; it carries nothing about the repository or the issue.
- A reviewer started by a version of fx from before the marker has none → its session counts as Build. This only affects changes in progress when fx is updated.
- A proposal revised after its approval, or work done while the issue waits on the person, lands in whichever stage the clock says → the split is close, not exact.
- The session that runs `fx:merge` is still going when the comment is posted → its last few messages are missing from the record.
- Codex's and pi's sessions aren't filed by a folder name fx can work out, so `grep` reads every one of their session files → slower for someone with thousands of sessions. Accepted for now.
- A Codex subagent's session is a file of its own without the reviewer's marker → a reviewer's subagents count as Build.
- On Windows the stores record `C:\…` paths; matching uses `native`, and is tried in CI's Git Bash through the fixtures rather than against real agents.
- A large Claude Code transcript takes `jq` about a second → `fx:issues` slows by that much per issue in progress.

## Open Questions

None.
