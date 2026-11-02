## 1. Fix

- [ ] 1.1 In `src/gh.rs`, add a helper that splits `self.repo` into an optional host and `OWNER/REPO` and builds the `api` args (`--hostname HOST` first when there is a host), with unit tests for `rbtg.ghe.com/rbt/rbot` (via `repo_from_url` on `https://rbtg.ghe.com/rbt/rbot.git`) and `rbt/rbot`
- [ ] 1.2 Use it in `sub_issues` and in both `api` calls of `add_sub_issue` (the POST keeps `--method POST -F`)
- [ ] 1.3 Run `cargo test` and `cargo clippy`
