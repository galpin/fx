## Why

`fx go` fails with a 404 on GitHub Enterprise repositories. The repo is stored as `HOST/OWNER/REPO`, which `gh --repo` accepts, but the sub-issue calls put it inside the `gh api` path (`repos/HOST/OWNER/REPO/...`). `gh api` wants a path relative to the API root and takes the host from `--hostname`.

## What Changes

- The three `gh api` calls (`sub_issues`, and both in `add_sub_issue`) pass `--hostname HOST` and the path `repos/OWNER/REPO/...` when the repo has a host. For github.com they stay as they are.
- A small helper on `Gh` splits the repo into an optional host and `OWNER/REPO`; a unit test covers it, driven by an Enterprise origin through `repo_from_url`.

## Impact

- `src/gh.rs` only (plus its tests). No change to how the repo string is stored.
