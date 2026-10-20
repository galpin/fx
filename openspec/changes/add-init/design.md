## Decisions

- **The setup has no issue,** so it is not a change in the log. `fx init` works in a worktree on a branch `fx/setup`, and lands it with the same squash as `fx merge`, with the message `chore: set up factory`. Running `fx init` again finds the worktree and carries on.
- **No review of the setup.** It is settings, OpenSpec's scaffold and an optional skill, all shown to the person before they merge.
- **Labels are created at once** with `gh label create --force`, since they live on GitHub.
- **The verify skill** is written by the verifier with `create-verification-skill`, into `.claude/skills/verify/`.
