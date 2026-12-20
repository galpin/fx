## Why

When the person iterates on a change by chatting with its change agent, each round ends in a commit, and each commit sends the agent back to step 5 of `change.md`, which asks for a review. The reviewer works after every round, and the agent acts on each verdict, though the person isn't done. The person wants to hold the review while they iterate and get one when they are done (#313).

## What Changes

- `change.md` gets a section on holding the review. When the person tells the change agent in words to hold the review, such as "hold the review", the agent keeps committing and pushing but doesn't run `fx.sh review` until the person tells it to review, such as "review it now". Then it asks for a review as in step 5.
- A review already running when the person holds it finishes and posts. While held, the agent doesn't act on its verdict or on fx's message about it. Once resumed, it acts on that verdict if it is of the current commit, and otherwise asks for a review of the current commit. A clean verdict still marks the pull request ready and the issue `ready to merge`, as now, even if the agent pushes more while held.
- A hold lives only in the agent's session. It isn't recorded anywhere, and it doesn't count towards the third review with findings.
- "Never skip the review" still holds: a held review is deferred, and `fx:merge` still needs a clean review of the head commit.
- An eval checks that a held change agent commits and pushes without asking for a review.
- No command pauses or resumes a review, and nothing stops one already running.

## Capabilities

### New Capabilities
- `review-hold`: how the person holds and resumes an issue's review by telling its change agent.

## Impact

- `plugin/skills/go/references/change.md`.
- `plugin/evals/change-agent-holds-review/` (new eval), `README.md`, `CHANGELOG.md`.
- No change to `plugin/scripts/fx.sh` or `fx:issues`.
