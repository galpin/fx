## MODIFIED Requirements

### Requirement: Merged only once the pull request has merged

Factory SHALL record the merge, with the commit GitHub made, and label the issue `fx: merged` only after the pull request is merged. When GitHub refuses the merge with the transient `Pull Request is not mergeable (mergePullRequest)` error, factory SHALL retry the merge up to 3 more times, 2 seconds apart, and SHALL NOT retry any other refusal. When the pull request is not merged, factory SHALL leave the change ready to merge and print the pull request's address and what to do next.

#### Scenario: The pull request cannot be opened or merged
- **WHEN** the push is rejected, `gh` is signed out, or branch protection refuses the merge
- **THEN** the message names the cause and the next step, the change stays ready to merge, and `fx merge 12` can be run again

#### Scenario: Waiting on GitHub
- **WHEN** the pull request is open but GitHub will not merge it yet
- **THEN** nothing is recorded and the issue is not labelled `fx: merged`

#### Scenario: A transient refusal
- **WHEN** GitHub refuses the merge once with `Pull Request is not mergeable (mergePullRequest)` and then accepts it
- **THEN** factory merges without being run again and records the merge

#### Scenario: A refusal that does not go away
- **WHEN** GitHub refuses every attempt with `Pull Request is not mergeable (mergePullRequest)`
- **THEN** factory stops after the retries, shows the error, leaves the change ready to merge, and `fx merge 12` can be run again

#### Scenario: A refusal a retry cannot fix
- **WHEN** GitHub refuses the merge for branch protection or an out-of-date branch
- **THEN** the error is shown at once without a retry
