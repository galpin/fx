## ADDED Requirements

### Requirement: fx:merge accepts fx's own archive commits after the reviewed commit

`fx:merge` SHALL accept a clean review of commit A when the pull request's head is A, or when A is an ancestor of the head and every commit after it has one parent, a subject starting `chore(spec): archive `, and changes only files under `openspec/`. Otherwise it SHALL refuse and say to run `fx:review` again. When GitHub refuses a merge after fx pushed an archive commit, fx SHALL say to run `fx:merge` again.

#### Scenario: GitHub refused the merge after the archive was pushed
- **WHEN** a clean review is of A, `fx:merge` archives the proposal as commit B on top of A and pushes it, and GitHub refuses the merge
- **THEN** fx says to run `fx:merge` again, and running it again merges the change without a new review

#### Scenario: Another commit after the review
- **WHEN** a clean review is of A, and a commit after A changes a file outside `openspec/` or isn't an archive commit
- **THEN** `fx:merge` refuses and says to run `fx:review` again
