## Context

`bot::run` writes `attempt_ended` as soon as the bot replies. The commit is made later by the caller (`drive.rs`), so `head` does not exist yet when the event is written.

## Decisions

- **Commit inside `bot::run`, before `attempt_ended`.** For a Propose, Build or Fix job, once the report is accepted, `run` commits the worktree with the message the caller used (`docs(openspec): propose #<n>`, or `chore: work in progress on #<n>`), and the callers drop their own commit. The proposal's later validation commit stays a no-op when nothing changed, as `commit_paths` already skips empty commits.
- **`head` is empty unless the attempt made a commit.** Compare `git rev-parse HEAD` before and after; equal means no commit, so a stuck, interrupted or no-change attempt records no `head` and gets no ref. This avoids pinning the previous attempt's commit twice.
- **Ref is `refs/fx/<n>/<attempt>`** via `git update-ref`, run in the worktree (refs are shared with the main repo, so it survives branch deletion). Attempt numbers come from the log's `next_attempt`, so they do not clash within a change.
- **Setting `keepAttempts`** is camelCase like `fxSkill`, a `bool` defaulting to `true` in `defaults()`, and it layers like any key. When `false`, `run` still commits as before but records no `head` and makes no ref.
- **`head: String`** with `#[serde(default)]` on `AttemptEnded`, written only when non-empty (`skip_serializing_if`), so old lines load and the log gains no empty field. `Cost` is untouched.

## Risks

- Moving the commit earlier changes when the proposal commit happens; a failed validation now leaves that commit on the branch. The revised proposal commits on top, and the branch is squashed on merge.
