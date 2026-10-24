## Context

The ledger is meant to be a flat view of the event log that can be rebuilt from it. A field only on `Cost` would break that, so the fx commit also goes on `AttemptEnded`, and `Cost` copies it.

## Decisions

- **Field names.** `fx` on `AttemptEnded` and `Cost`, `base_sha` on `Started`. `base` keeps meaning the branch name.
- **Old lines.** All three fields use `#[serde(default)]`, so earlier logs and ledgers load with an empty value. Nothing back-fills them.
- **Build value.** `build.rs` shells out to `git` (AGENTS.md: Git only through the CLI) and emits `cargo:rustc-env=FX_COMMIT=<value>`. Any failure, such as no `.git` or no `git` binary, yields `CARGO_PKG_VERSION`. A comment in `build.rs` names `examples/eval.rs` as the other place that builds the same string. They cannot share code, because a build script cannot depend on an example.
- **Staleness.** Cargo reruns `build.rs` only when told. It emits `rerun-if-changed` for the paths from `git rev-parse --git-path HEAD`, the current ref (`git symbolic-ref -q HEAD`, then `--git-path`) and `index`. `--git-path` is needed because in a worktree `.git` is a file. The dirty flag is therefore as of the last `build.rs` run, which a doc line states.
- **Base SHA.** `start()` runs `git rev-parse <base>` once, before `worktree add`, and passes the SHA to `worktree add` as well as to `Started`. The setup command cannot move it, and the recorded value is exactly what the worktree was made from. It is the full SHA, so it can pin an eval case.
- **Where the constant lives.** One `pub const FX: &str = env!("FX_COMMIT")` in `src/log.rs`, used by `bot.rs` for both the event and the cost. Nothing else reads it.

## Risks

- The dirty marker can lag the tree between `build.rs` runs. Accepted, and documented.
- An empty `fx` on old lines means "before this was recorded". A reader of the ledger must treat empty as unknown.
