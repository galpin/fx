## ADDED Requirements

### Requirement: Attempts keep their commit

When an attempt for propose, build or fix ends having produced a commit, its `attempt_ended` event SHALL hold `head`, the full SHA of that commit, and factory SHALL pin the commit with the local ref `refs/fx/<issue>/<attempt>`. The ref SHALL survive `git gc` and SHALL still resolve after the change is dropped or merged and its branch is deleted. No ref SHALL be pushed. An attempt that produced no commit SHALL have no `head` and no ref. `costs.jsonl` SHALL NOT hold `head` or any diff text. When the setting `keepAttempts` is `false`, no `head` SHALL be recorded and no ref made.

#### Scenario: A build is dropped
- **WHEN** a build attempt commits and the change is then dropped
- **THEN** its `attempt_ended` holds `head` and `refs/fx/<issue>/<attempt>` still resolves to it

#### Scenario: Keeping is off
- **WHEN** `keepAttempts` is `false` and a build attempt commits
- **THEN** its `attempt_ended` has no `head` and no `refs/fx/` ref exists

#### Scenario: A stuck attempt
- **WHEN** an attempt ends stuck without a commit
- **THEN** its `attempt_ended` has no `head`

### Requirement: Lines written before head was recorded still load

Reading the log SHALL accept an `attempt_ended` event without `head`, and `head` SHALL read as empty.

#### Scenario: An old log
- **WHEN** `events.jsonl` holds an `attempt_ended` with no `head`
- **THEN** the change loads and its `head` is empty
