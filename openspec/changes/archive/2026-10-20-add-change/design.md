## Decisions

- **Builder work is committed for it.** After every builder step, factory commits anything the bot left uncommitted, so checks and review always see the whole worktree.
- **Findings are numbered by the fold,** in the order they were raised, so the ids the builder and the lead see match the log whatever a bot wrote.
- **The next stage is a fold.** `next(change)` reads the change's events and returns the one thing to do now: shape, approve, build, checks, fix, verify, checkpoint, review, fix findings, message, or ask to merge. `fx shape` and `fx build` both loop on it. Resuming is running the loop again; an interrupted attempt has no `AttemptEnded` and runs again.
- **One builder, one session.** The builder works through `tasks.md` in the worktree and commits as it goes. factory gives it the proposal path, the triage notes and its skills.
- **Checks run in the worktree** in order, stopping at the first failure. Their output's last 4,000 characters go to the fix step.
- **Fix steps:** up to two after a failed check, the second on `strong`. Then the lead.
- **Verify** runs only when `verify` names a skill. The verifier reports `done`, `findings` or `stuck`.
- **Review** is one reviewer session on `standard` with the bundled review skills, reporting findings. Findings go to one builder fix step, whose report resolves each one as fixed or waived with a reason. Then checks again. There is no second review in the MVP.
- **The lead** is called when the builder is stuck, checks still fail after two fixes, the verifier is stuck, or findings stay unresolved. Its report names one tool: `run_step` (a builder step with a goal), `waive_finding`, `ask_you`, or `give_up`. factory refuses a tool the state does not allow and counts each call against a budget of six; at zero the lead may only `ask_you` or `give_up`.
- **The estimate** is the median cost of the project's last ten merged changes, as a range of half to one and a half times it, once five have merged. Before that there is no estimate.
- **Overlaps** compare the files the shaper predicts with the files every other live change has touched (`git diff --name-only` against its base).
- **The scribe** writes the message on `cheap`. factory checks the Conventional Commit header and sends a bad one back once.
- **Branches** are `fx/<issue>-<slug>`, worktrees `~/.factory/<owner>__<name>/worktrees/<issue>`, made from the branch the person's checkout is on.
- **Setup** runs in a new worktree before the first bot works in it.
- **Only a give-up fails a change.** A stuck shaper or lead leaves the change waiting for `fx build`; a stuck scribe falls back to the issue's title as the message; a proposal that fails `openspec validate` goes back to the shaper twice before the change fails.
- **Setup runs before the change is recorded,** so a failed setup leaves nothing behind and `fx shape` can be run again.
- **Verify runs again** after review fixes and after a revision at the checkpoint.
