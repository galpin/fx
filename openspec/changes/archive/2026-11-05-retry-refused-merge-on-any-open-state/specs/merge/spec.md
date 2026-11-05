## MODIFIED Requirements

### Requirement: Merged only once the pull request has merged

Factory SHALL record the merge, with the commit GitHub made, and label the issue `fx: merged` only after the pull request is merged. When `gh pr merge` fails with a GraphQL message, factory SHALL read the pull request's `mergeable` and `mergeStateStatus` and decide from them, not from the message's wording. When the status is `BLOCKED`, factory SHALL stop and say the pull request needs reviews or required checks. When the status is `BEHIND` or `DIRTY`, factory SHALL stop retrying and run the landing again from the fetch, at most once more per merge, and stop with an error if the pull request is still `BEHIND` or `DIRTY`. For any other status, including `UNKNOWN`, `CLEAN`, `UNSTABLE`, `HAS_HOOKS` and `DRAFT`, factory SHALL wait and retry. When `gh` fails with no GraphQL message because of a timeout, a reset connection or an HTTP 5xx, factory SHALL wait and retry without reading the state. Any other failure SHALL stop at once with the error. Factory SHALL wait 2, 4, 8, 16 and 30 seconds between attempts, `FX_MERGE_RETRY_WAIT_MS` replacing the 2 seconds as the base so that 0 makes every wait 0, and SHALL print once that it is waiting for GitHub to finish checking the pull request. When the retries run out, the error SHALL name the `mergeable` and `mergeStateStatus` last read. When the pull request is not merged, factory SHALL leave the change ready to merge and print the pull request's address and what to do next.

#### Scenario: The pull request cannot be opened or merged
- **WHEN** the push is rejected, `gh` is signed out, or branch protection refuses the merge
- **THEN** the message names the cause and the next step, the change stays ready to merge, and `fx merge 12` can be run again

#### Scenario: Waiting on GitHub
- **WHEN** the pull request is open but GitHub will not merge it yet
- **THEN** nothing is recorded and the issue is not labelled `fx: merged`

#### Scenario: A transient refusal
- **WHEN** GitHub refuses the merge, with any wording, while the pull request's `mergeStateStatus` is `UNKNOWN`, and later accepts it
- **THEN** factory merges without being run again, shows no error, and records the merge

#### Scenario: A refusal that does not go away
- **WHEN** GitHub refuses every attempt while the pull request reads `CLEAN`
- **THEN** factory stops after the last wait, shows the error with the status `CLEAN`, leaves the change ready to merge, and `fx merge 12` can be run again

#### Scenario: A refusal while the pull request is still a draft
- **WHEN** GitHub refuses the merge while the pull request reads `DRAFT`, and later accepts it
- **THEN** factory merges without being run again and shows no error

#### Scenario: Blocked
- **WHEN** GitHub refuses the merge and the pull request is `BLOCKED`
- **THEN** factory stops at once, saying it needs reviews or required checks, without a retry

#### Scenario: The base moved
- **WHEN** GitHub refuses the merge and the pull request is `BEHIND` or `DIRTY`
- **THEN** factory fetches, rebases, checks, pushes and merges again once, and a conflict goes back to a builder as a rebase conflict does

#### Scenario: A network error
- **WHEN** `gh pr merge` fails with a timeout and then succeeds
- **THEN** factory retries and merges

#### Scenario: A refusal a retry cannot fix
- **WHEN** `gh pr merge` fails because `gh` is signed out
- **THEN** the error is shown at once without a retry
