## Why

`fx merge` lands a change by moving the base branch on the person's machine, so nobody else sees how it merged and the person must push afterwards. Landing through a GitHub pull request makes the merge visible to everyone on the repository.

## What Changes

- On yes, `fx merge` pushes the change's branch, opens a pull request against the base branch with `gh`, and squash-merges it there, so history stays one commit per change ending `Fixes #<n>`.
- Once a change is shaped, factory pushes its branch and opens a draft pull request, pushes again after each step, and prints the address whenever it shows the change; the address is in the event log. The draft stays a draft through build, checks and review; it is marked ready when the change reaches `Merge?`, turned back into a draft by a revise there, and merged on yes.
- The change is recorded as merged, with the commit GitHub made, only after the pull request has merged. The issue then gets `fx: merged`.
- The base is now the base on `origin`: the rebase, and the check that nothing was undone, run against the fetched remote tip. Local commits on the base that were never pushed are not part of the change.
- The local base branch no longer moves as the way a change lands. After the merge it is brought up to date with `origin` on a best-effort basis.
- When the pull request cannot be opened or merged (no remote access, `gh` signed out, branch protection, a failing required check), factory says what to do next and leaves the pull request open; `fx merge` run again picks it up.
- **BREAKING**: "factory never pushes" no longer holds. It pushes a change's own `fx/` branch when the person confirms the merge, and nothing else. `fx init` still lands locally and never pushes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `merge`: the change lands through a pull request that factory opens and merges on confirmation, instead of a local commit on the base.
- `init`: the setup commit no longer lands "the way `fx merge` lands a change"; it is stated on its own and stays local.

## Impact

- `src/merge.rs`: the landing path; `land_commit` and its local fast-forward move to `src/init.rs`, its only remaining user.
- `src/gh.rs`: find, open and merge a pull request.
- `examples/fake_gh.rs`, `tests/sandbox/mod.rs`, `tests/change.rs`: a fake `gh pr` that merges into a local bare repository standing in for `origin`.
- `README.md`, `docs/concepts.md`: the merge steps, the `merged` label's meaning, the "never pushes" rule.
- The event log gains `PullOpened { url }`; `Merged { commit }` is unchanged.
