## ADDED Requirements

### Requirement: gh api on Enterprise hosts

When the repository is on a host other than github.com, every `gh api` call SHALL pass `--hostname HOST` and a path of `repos/OWNER/REPO/...`, and SHALL NOT put the host in the path. For github.com it SHALL pass no `--hostname`.

#### Scenario: Sub-issues on GitHub Enterprise
- **WHEN** the repository is `rbtg.ghe.com/rbt/rbot` and factory reads the sub-issues of #28
- **THEN** it runs `gh api --hostname rbtg.ghe.com repos/rbt/rbot/issues/28/sub_issues?per_page=100`

#### Scenario: Sub-issues on github.com
- **WHEN** the repository is `rbt/rbot`
- **THEN** it runs `gh api repos/rbt/rbot/issues/28/sub_issues?per_page=100` with no `--hostname`
