## MODIFIED Requirements

### Requirement: Dollars come from the agent's own figure, or from a public price list

Where a session record gives its cost in dollars, as pi's does, fx SHALL use that figure. Otherwise fx SHALL price the tokens from LiteLLM's public list of prices per model, pricing cached tokens at their own rates. fx SHALL download the list with `gh`, keep a copy in its home folder, and download it again only when the copy is more than a day old. When a download fails fx SHALL use the copy it has. For a model the list doesn't have, or when fx has no list, fx SHALL give the tokens and no dollars, and SHALL mark the issue's dollar total as incomplete. Usage under Codex's `codex-auto-review` model, which `codex --approve-for-me` runs its guardian subagent on and which is free, SHALL be priced at $0: its tokens count, and it doesn't mark the total incomplete.

#### Scenario: pi session
- **WHEN** a pi session records a cost of $0.05
- **THEN** fx reports $0.05 for it, whatever the list says

#### Scenario: Known model
- **WHEN** a Claude Code session used a model in the list
- **THEN** fx reports its dollars from the list's prices for input, cached input, cache writes and output

#### Scenario: Unknown model
- **WHEN** a session used a model the list doesn't have
- **THEN** its tokens are reported, its dollars are not, and the total shows it is incomplete

#### Scenario: Fresh copy
- **WHEN** fx's copy of the list is less than a day old
- **THEN** fx prices from the copy without downloading

#### Scenario: Offline with no copy
- **WHEN** the list can't be downloaded and fx has no copy
- **THEN** Claude Code and Codex sessions show tokens and no dollars, and pi sessions still show their own dollars

#### Scenario: Codex's guardian
- **WHEN** a Codex agent ran with `--approve-for-me` and its guardian subagent's session in the worktree used `codex-auto-review`
- **THEN** that session's tokens are reported at $0, and the total is complete if every other model has a price
