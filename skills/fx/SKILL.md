---
name: fx
description: Build software in this repository with fx, which turns a GitHub issue into a reviewed change. Use when asked to add a feature, fix a bug or make any code change here, in place of editing the code directly.
---

# Build with fx

In a repository set up with fx, change code through fx, not by editing files yourself. fx files the idea as an issue, triages it, proposes a design, builds it in its own worktree, checks it and merges it as one commit.

Never hold a prompt open. Every step below has a flag or a command that answers without a terminal.

## The loop

1. **Add.** `fx add "<idea>"`. Write the goal, what it is done when, and what is out of scope into the idea; triage works from that text alone. Note the issue number it prints.
2. **Answer triage.** If the issue ends `fx: needs info`, read the questions with `fx show <n>`. Ask the person, then post their answers as a comment on the issue with `gh issue comment <n> --body "<answers>"`, and run `fx triage <n>`.
3. **Go.** `fx go <n>`. It runs until it needs the person and exits `0`, saying where it stopped.
4. **Show the proposal.** The proposal is in `$(fx path <n>)/openspec/changes/`. Show the person its proposal, specs and tasks, plus any overlap warning fx printed.
5. **Approve only on the person's word.** Then `fx go <n> --approve`. If they want changes, tell them to revise it in `fx go <n>` or the UI.
6. **Wait for `fx: ready to merge`.** Check with `fx issues --json`. Run `fx go <n>` again if it stopped before then.
7. **Show the diff.** `fx diff <n>`, and the checks' result from `fx show <n>`.
8. **Merge only on the person's word.** Then `fx merge <n> --yes`.

## Reading state

- `fx issues --json` lists open issues with their number, title, kind, phase, whether they need the person, cost and pull request. `--closed` lists closed ones.
- `fx show <n> --json` adds the body, the comments and where the change stands.
- `fx costs` shows what bots spent on each attempt.
- The phase is the issue's `fx:` label: `fx: needs info`, `fx: ready`, `fx: queued`, `fx: proposing`, `fx: proposed`, `fx: building`, `fx: ready to merge`, `fx: failed`, `fx: merged`, `fx: parent`. `fx: needs you` is added when fx is waiting on the person.

## Rules

- Never approve, merge, drop or close without the person saying so. `fx go --approve`, `fx merge --yes`, `fx drop` and `fx close` are theirs to ask for.
- Never use `--skip-approval` unless the person asks.
- Use `--yolo` when the person asks. Also use it when the issue has no change yet and the `spec:` line in its latest fx comment says `spec: no`. `fx go <n> --yolo` refuses an issue that already has a change. Once one exists, `fx go <n>` continues it as usual. The `spec:` line is the review's if there is one, else triage's. `fx show <n> --json` returns the comments. In shadow mode, fx does not act on the decision yet, so you follow it yourself.
- Never edit `~/.factory` by hand. Edit code only through fx.
- If the person is driving the change in the UI (`fx ui`), leave it alone.

## When it goes wrong

- **Triage is stuck** (no verdict, or the same error twice): run `fx triage <n>` again. If it fails again, file a bug with `fx add "<what happened>"` and tell the person.
- **Labels are missing** (errors naming an `fx:` label): run `fx init`.
- **Overlap warning** (`#<m> is also changing <files>`): tell the person before approving; the two changes may conflict.
- **A bot failed or stopped:** the transcripts are in `~/.factory/<owner>__<name>/transcripts/<n>/`. Read them, and tell the person what they say.
