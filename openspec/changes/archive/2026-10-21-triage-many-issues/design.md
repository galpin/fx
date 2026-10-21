## Decisions

- **One after another.** The loop runs `triage::triage` per issue in order. Output and prompts would interleave if runs overlapped, and nothing needs the speed.
- **Keep going after an error.** Each issue's verdict is independent, and a batch that stops at the first live change wastes the rest. Each error is printed as it happens with `out::failed`, prefixed with the issue number, and the command exits non-zero if any failed. A single failing issue therefore still prints its error and exits non-zero, as today.
- **Shape offer only for one issue.** Offering it after each ready verdict would block the batch on input and start a long shape mid-batch. With one number, behaviour is unchanged. After a batch, `fx shape <n>` is the next step.
- **Collapse duplicates**, keeping first occurrence, so an issue isn't triaged twice (the second run would be a pointless second agent run).
- **Ctrl-C** stops the batch: after an interrupted issue the loop ends and `main` exits 130 as today. Issues already finished keep their results.
