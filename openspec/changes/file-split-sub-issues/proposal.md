## Why

After a `split` verdict factory labels the issue, comments, and stops. A person then files each sub-issue by hand, and `fx triage --all` can leave several issues with the same chore. The sub-issues are already structured in the verdict, so factory can file them.

## What Changes

- On a `split` verdict, `fx triage 12` (one number, not `--all`) asks `File N sub-issues? [y]es / [n]o`. The proposer's split at `fx go` asks the same.
- New `fx split 12` files the sub-issues of #12's latest split, for the deferred case.
- Each sub-issue is created with the `covers` text and `Split from #12` as its body, then linked to #12 as a GitHub sub-issue with `gh api`. If the link fails, the issue stays filed and the `Split from #12` line is the fallback.
- The proposer's split is now logged (new `split` event), since only the triager's was. Each filed child is logged (`sub_filed`), so a re-run skips titles already filed.
- #12 stays open, keeps `fx: split`, and stays off the queue.
- Filing issues becomes a deliberate write in docs/concepts.md, the README, the triager's role file and the specs.

## Impact

- Code: `src/main.rs`, `src/drive.rs`, `src/gh.rs`, `src/log.rs`, `tests/examples/fake_gh.rs`.
- Docs and specs: `docs/concepts.md`, `README.md`, `roles/triager.md`, `CHANGELOG.md`, and the `cli`, `triage`, `change`, `event-log`, `github` specs.
- Out of scope: closing the parent when the last child merges, bot-written sub-issue bodies, build order as dependencies.
