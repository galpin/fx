## Context

`out::choose` derives each key from the choice's first letter and, unattended (`FACTORY_YES`), returns the first choice. `Approve?` and `Go on?` ask once; `Merge?` already loops. `change.pull` is the pull request's URL when there is one.

## Decisions

- **One helper on `Steps`** wraps `out::choose`: it inserts `"open"` at index 1 when `change.pull` is set, loops on `o` by opening the pull request and asking again, and returns any other key. All three prompts call it, so the choice means the same everywhere and `Approve?`/`Go on?` need no loops of their own.
- **`gh pr view <url> --web`**, as `fx open` uses `gh issue view --web`: `gh` opens the browser on every platform and prints the URL when it cannot, so there is no new dependency or per-OS code. The URL is passed because it is already known; no branch lookup.
- **Second position.** Yes stays first, so unattended runs still take yes. `o` collides with no other key in the three prompts.
- **Failure is not fatal.** An error from `gh` is shown with `out::failed` and the question is asked again.
- **Lead questions are untouched.** They are numbered options, not `choose` prompts.
