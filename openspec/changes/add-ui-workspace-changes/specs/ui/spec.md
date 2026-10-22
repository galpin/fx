## ADDED Requirements

### Requirement: The diff route

`GET /api/runs/:n/diff` SHALL return the live change's `git diff` against the merge base of its base branch and the worktree's `HEAD`, run in the worktree, so commits and uncommitted edits to tracked files both appear, plus the path of the changed file whose modification time is latest. For an issue with no live change the route SHALL return an error.

#### Scenario: A change with work in it
- **WHEN** #12's change has a commit and an uncommitted edit
- **THEN** the route returns one diff holding both, and names the edited file as the most recent

### Requirement: The Changes tab

The workspace's Changes tab SHALL list the changed files with a status letter, name, folder and counts, and SHALL show the chosen file's hunks with old and new line numbers, the sign, and the diff tints from the tokens. A Follow agent switch, on by default, SHALL keep the most recently written file chosen; picking a file SHALL turn it off. The workspace header SHALL show the number of files and the lines added and removed. The diff SHALL refetch on events and, while an attempt is open, every few seconds.

#### Scenario: Pick a file
- **WHEN** the person picks a file in the list
- **THEN** its hunks show, and Follow agent is off
