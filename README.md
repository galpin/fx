# factory

**factory turns issues into reviewed, shippable changes.** Bots do the work. You decide what gets built and what gets merged.

> fx is moving to a plugin for Claude Code and Codex, in [`plugin/`](plugin/README.md). The rest of this README describes the `fx` command it replaces.

Coding agents make writing code fast. factory runs them as **bots**, each with one job, and puts every change through checks it runs itself, a review by other bots, and your approval.

```mermaid
flowchart TB
    issue([GitHub issue]) --> triage[Triage<br/><i>is it clear?</i>]
    triage -. needs info .-> issue
    triage --> queue{{You queue it}}
    queue --> propose[Propose<br/><i>design and estimate</i>]
    propose --> approve{{You approve it}}
    approve --> build[Build<br/><i>one bot works through the design</i>]
    build --> verify[Verify<br/><i>factory runs your checks</i>]
    verify --> review[Review<br/><i>by bots that didn't build it</i>]
    review -. findings .-> build
    review --> merge{{You merge it}}
    merge --> commit([One commit<br/>on your branch])

    classDef you fill:#fde68a,stroke:#b45309,color:#1c1917
    class queue,approve,merge you
```

<sub>Yellow: your three decisions. Everything else is the same for every change.</sub>

## How it works

1. **Triage.** A bot reads each issue and decides whether it's clear enough to work on. If it isn't, factory asks the reporter on the issue.
2. **Queue.** You pick the issues to work on.
3. **Propose.** Bots write a design for each one, as an [OpenSpec](https://github.com/Fission-AI/OpenSpec) proposal. factory adds a cost estimate, and the files and specs they expect to touch. It then pushes the change's branch and opens a draft pull request, so you can follow the proposal and the work on GitHub. It stays a draft through build, checks and review: on GitHub, draft means the bots are still working.
4. **Approve.** You read the design and its estimate, and decide whether to build it.
5. **Build.** A bot works through the design's tasks on the change's own branch, away from your checkout. It plans the work itself, as your coding agent already does.
6. **Verify and review.** factory runs your checks itself; a bot saying "tests pass" counts for nothing. Bots that didn't write the code review it, and anything they find goes back to be fixed.
7. **Merge.** You decide. factory squashes the change into one [Conventional Commit](https://www.conventionalcommits.org/) through a pull request on GitHub, so everyone can see how it merged.

Every issue's stage shows on GitHub as a label, such as `fx: proposed` or `fx: ready to merge`, so everyone can see where things stand.

## A fixed process

Every change goes through the same stages in the same order. No bot can skip a stage or approve its own work, so every change that reaches you has passed checks factory ran and a review by bots that didn't write it.

It also makes cost trackable. factory records what each stage of each change spends, and because every change has the same stages, those costs compare across changes. That's where the estimate you approve against comes from, and it shows where your money goes: proposing, building, fixing or review.

Every cost lands in one ledger, `~/.factory/costs.jsonl`, a line per attempt across all your projects, ready for `jq` or a spreadsheet. Each line carries the commit `fx` was built from, so a change in fx shows apart from a harder issue, and each change's start records the commit its worktree was made from.

**Yolo** is the one exception, and only you can set it. It skips triage, the design and your approval, for a change too small to need them. Verification, review and your merge still apply.

factory doesn't plan the code. Your coding agent already plans well, with the code in front of it. factory adds what an agent can't give itself: checks it can't fake, review by bots that didn't write the code, and your decisions at the points where money is spent.

A **lead** bot steps in when something goes wrong. It adds a fix, waives a finding with a reason, asks you, or gives up. But it can never skip verification or review, because it has no tool to do so.

## Opinionated, for now

factory ships one way of working. You can replace a role's skills, but you can't swap out the stages:
- **Spec-driven.** Every change starts as an [OpenSpec](https://github.com/Fission-AI/OpenSpec) proposal that you approve. A repository without OpenSpec gets it from `fx init`. Only yolo changes skip the proposal.
- **Skills are bundled.** Each bot's role comes with its skills, pinned to a version, so factory works the same in every repository with nothing to install. A project can replace a role's skills with its own list, bundled ones included or left out.
- **Issues follow one format.** People write issues however they like. Triage rewrites each one into factory's format for its kind, such as Steps to reproduce, Expected and Actual for a bug, and keeps the original text in a collapsed section. The format ships in the bundled triage skill, so everything after triage can rely on it.

These rules may relax once real projects have used them.

## Agents, over ACP

factory talks to coding agents through the [Agent Client Protocol](https://agentclientprotocol.com) (ACP), the open protocol editors such as Zed use to drive an agent. It never scrapes a terminal or calls a model's API itself. Every bot is one ACP session on an agent you already use and are signed in to, so its cost and limits are your agent's own.

Any agent with an ACP adapter works:

| Agent | ACP command |
| --- | --- |
| Claude Code | `npx -y @agentclientprotocol/claude-agent-acp` |

You set which agents factory may start, and which models each **tier** runs on, in your own `~/.factory/settings.jsonc`:

```jsonc
{
  "agents": {
    "claude": { "command": "npx -y @agentclientprotocol/claude-agent-acp@0.89.1" },
    "codex":  { "command": "npx -y @zed-industries/codex-acp@0.7.0" }
  },
  "tiers": {                      // agent/model, first choice first
    "cheap":    ["claude/haiku", "codex/gpt-5-mini"],
    "standard": ["claude/sonnet", "codex/gpt-5"],
    "strong":   ["claude/opus"]
  }
}
```

- **Roles pick a tier, not a model.** The scribe runs on `cheap`, the lead on `strong`, the builder on whatever tier the proposer chose, a second fix on `strong`, and every other role on `standard`. `roles.<role>.tier` changes a role's tier. factory takes the first model in the tier whose agent starts.
- **Agents and tiers are yours, not the team's.** They live in your user settings, so each person runs factory on the agents they have. A repository can still ask for a stronger tier for a role.
- **Without a settings file,** factory runs Claude Code, with `claude/haiku`, `claude/sonnet` and `claude/opus` as the three tiers.
- **`limit`** is how many changes `fx ui` drives at once, default 2. It is yours, like `agents` and `tiers`.
- **Pin the adapter's version** in `command`, so an adapter update doesn't change how bots behave mid-change.
- **`env` sets variables on an agent's process,** for settings such as `OLLAMA_HOST` or `CLAUDE_CONFIG_DIR`: `"opencode": { "command": "opencode acp", "env": { "OLLAMA_HOST": "http://box:11434" } }`. Values are literal, with no `$HOME` or `~` expansion. A repository's `.factory/settings.jsonc` is committed, so keep secrets in your user settings.

## Why

Coding agents can write most of a change now. Getting from an issue to a change you trust is still a person's job, and most of that job is supervision:
- working out what the issue asks;
- settling the design;
- keeping the work on its own branch;
- rerunning the tests;
- getting a second pair of eyes;
- watching the cost.

That's fine for one issue. With five at once, you spend the day watching terminals.

factory does the supervision. You make three decisions per change: **what to work on, whether the design is worth building, and what merges**. Everything that waits on you carries one label, `fx: needs you`.

## Getting started

Installing from source needs Rust and [Node.js](https://nodejs.org/), which builds the web page. To run, you need [`gh`](https://cli.github.com/) and a coding agent with an [ACP](#agents-over-acp) adapter, such as Claude Code or Codex, both signed in.

```sh
uv tool install git+https://github.com/galpin/factory   # installs `fx`; or: cargo install --path .
cd ~/code/your-project
fx init
```

`fx init` checks that `gh` and your agent work. A bot reads your `AGENTS.md`, README and CI to find how the project is checked, such as `npm test`, runs those checks once, and asks you to confirm them. Then it sets up what factory needs and the repository is missing:
- OpenSpec;
- factory's labels;
- optionally, a skill that lets bots drive your app to verify changes.

That setup lands as one commit, `chore: set up factory`, on your current branch. It is not a change, so it has no issue.

Then work through an issue:

```sh
fx issues        # your issues and where each stands
fx triage 12     # is #12 clear enough to work on?
fx go 12         # start or continue #12 until it needs you
```

`fx go` runs in your terminal and asks you at each stop: approve the design, answer a question, merge the result. Answer **later** and it exits, leaving the change waiting for you; `fx go 12` carries it on. Ctrl-C stops the change without losing anything. Every command names the change by its issue number.

## Commands

| Command | What it does |
| --- | --- |
| [`fx init`](#fx-init) | sets factory up in this repository |
| [`fx issues`](#fx-issues) | your issues and where each stands. Bare `fx` does the same. `--closed` lists closed issues instead, and `--json` prints them as JSON |
| [`fx show 12`](#fx-show) | print #12's details and comments in your terminal, or as JSON with `--json` |
| [`fx triage 12`](#fx-triage) | is #12 clear enough to work on? `--all` does every untriaged issue |
| [`fx add "idea"`](#fx-add) | file an idea as an issue and triage it |
| [`fx go 12`](#fx-go) | start or continue #12 until it needs you |
| [`fx diff 12`](#fx-diff) | show #12's change so far as a git diff |
| [`fx path 12`](#fx-path) | print the path of #12's change worktree |
| [`fx costs`](#fx-costs) | what bots spent on each attempt in this project, with each issue's total under its attempts and the project total |
| [`fx merge 12`](#fx-merge) | land #12's change as one commit. `--yes` doesn't ask first |
| [`fx drop 12`](#fx-drop) | throw #12's change away. `--yes` doesn't ask first |
| [`fx close 12`](#fx-close) | close #12 on GitHub as not planned |
| [`fx open 12`](#fx-open) | open #12 on GitHub in your browser |
| [`fx settings`](#fx-settings) | each setting and where it comes from |
| [`fx roles`](#fx-roles) | each role's stage, tier, models and skills |
| [`fx ui`](#fx-ui) | serve the web UI on this machine and open it in your browser |

### What every command shares

- **Where it runs.** Every command needs a git repository whose `origin` is on GitHub, with `gh` signed in. Anywhere else, it says so and exits `1`.
- **Issue numbers only.** A change is named by its issue number. One issue has at most one live change, so `12` is enough. You never type a change id or a branch name.
- **Interactive.** A command drives its change in the foreground and asks you whenever the change needs you. Each stop prints the change's pull request link as `pull request: <url>` just before it asks, when the change has one. Each prompt offers **later**, which exits and leaves the change waiting for you, labelled `fx: needs you`. Without a terminal, a command never prompts. It stops wherever the change needs you.
- **Exiting stops; it never undoes.** Ctrl-C asks the bot to cancel, records what it spent, and exits; a second Ctrl-C kills it at once. Closing the terminal does the same. The change keeps everything done so far, and `fx go 12` carries it on. Only `fx drop` throws work away.
- **One driver per change.** A command that drives a change holds its lock. A second one refuses and names the process that holds it.
- **Output.** A command prints one line per step as the step finishes, with its cost. At the end it prints where the change stands and the cost so far.
- **Exit codes.** A command exits `0` when it finished or the change waits on you, `1` when the change failed or the command refused, and `130` when you interrupted it.

### fx init

```
fx init
```

Sets factory up in this repository. Run it again at any time; it offers only what is still missing.

1. **Checks** that the repository has a commit and no uncommitted changes in `.factory`, that `gh` is signed in, that your coding agent starts, and that `origin` is on GitHub.
2. **Finds your checks.** A read-only bot, `init-checks`, reads `AGENTS.md`, `CLAUDE.md`, the README, the CI workflows in `.github/workflows/`, and the build files, such as `package.json`, `Cargo.toml`, `Makefile` or `justfile`. It proposes a `setup` command and named checks in order, such as `types: npm run typecheck` and `test: npm test`, each with where it found it.
3. **Runs them once** on a clean worktree of your current branch. A check that fails there would fail every change, so init shows the failure and asks you to fix or drop that check before going on.
4. **Asks you to confirm or edit** the setup and checks. Edited checks run again before init goes on.
5. **Sets up what factory needs.** Each asks first, and turning one down stops init with the reason:
   - OpenSpec, if the repository has none;
   - factory's labels, which it creates on GitHub straight away, because labels live there and not in the repository. A label you already have, in any case, is left as it is. A repository that still has `fx: shaping` gets it renamed to `fx: proposing`, so issues that carry it keep their stage.
6. **Offers a verify skill**, written by a bot, `init-verify-skill`, that drives your app to check a change. Without one, your checks are the only proof a change works, and the proposer can't reproduce a bug in the real app. Turning it down writes `"verify": null` with the rest of the setup, and init doesn't offer it again once that is committed.
7. **Builds the setup** in a worktree on the branch `fx/setup`: `.factory/settings.jsonc` with your checks, and whatever you accepted. Nothing else in the worktree is committed. It is not a change, so it has no issue and no events in the log.
8. **Asks** `Merge? [y]es / [l]ater`. **Yes** lands the setup as one commit, `chore: set up factory`, directly on your branch, with no pull request; nothing is pushed. **Later** exits, and so does a landing that fails; the setup waits on `fx/setup`, and the next `fx init` goes straight to this question.

### fx issues

```
fx issues
fx issues --closed
fx issues --json
```

Lists the repository's open issues and where each stands. It writes nothing. Running `fx` with no command does the same. `--closed` lists the closed issues instead, newest first, in the same table; it shows no action for them, and like the open list it stops at 200.

`--json` prints one JSON array instead of the table, in the same order, and nothing else on stdout. Each issue is `{number, title, kind, phase, needs_you, cost, pull_request}`: `kind` and `phase` are the names the table shows, or `null`; `needs_you` is true when the table says `needs you`; `cost` is the issue's total in US dollars, `0` when it has none; `pull_request` is the address of the change's pull request, or `null`. It combines with `--closed`.

```
 #   KIND         STAGE            TITLE                              COST
 12  bug          ready to merge   Reminders send twice               $1.64   needs you
 15  enhancement  building         Team defaults for reminder time    $0.90   stopped · fx go 15
 18  bug          proposed         Rate-limit headers missing         $0.40   needs you
 21  enhancement  queued           Snooze from the notification
 22  bug          needs info       Crash on login
 23                                Dark mode                                   not triaged
```

It lists the open issues as one flat list by issue number, newest first, whatever their standing. It reads GitHub on every run and keeps no cache. It flags a stale verdict when an issue's body or comments changed after triage. A verdict on GitHub counts when this computer's log has none: an issue whose body starts with the `fx:issue` marker, or that carries an `fx:` stage label, `duplicate` or `wontfix`, is not shown as `not triaged`, and with no log there is no basis to call it stale.

### fx show

```
fx show 12
fx show 12 --json
```

Prints #12 in the terminal, so you can read it without opening GitHub.

- **Header.** The number and title, then whether the issue is `open` or `closed`, who opened it and when, its labels when it has any, and its URL.
- **Body, then comments.** The issue's body, then each comment in order, with its author and date.
- **Plain.** Colour only marks the state, and it is left out when the output is piped or `NO_COLOR` is set.
- **No such issue.** `#999 does not exist on GitHub` and exit `1`.

`--json` prints one JSON object instead: the fields `fx issues --json` gives for the issue, plus `body` and `comments`, a list of `{author, created_at, body}` in order. A missing issue still exits `1`.

It reads GitHub on every run and writes nothing.

### fx triage

```
fx triage 12
fx triage 1 2 3
fx triage --all
```

The triager reads #12, with its comments and the images in them, and gives a verdict. Name several issues to triage each one in turn, in the order given; a number given twice is triaged once. If one fails, factory prints the error, carries on with the rest, and exits `1` at the end. `--all` triages every open issue that `fx issues` shows as `not triaged`, newest first, and says how many it will do first. It skips issues with a verdict, in the log or on GitHub (stale ones too), a change in progress, a place in the queue or a needs-you mark; it can't be combined with issue numbers, and with nothing to triage it says so and exits `0`.

| Verdict | What factory writes to the issue | Then |
| --- | --- | --- |
| **ready** | `fx: ready`, the kind label, the body in the issue format, and a verdict comment with notes for the proposer | with one number (not `--all`), asks `Start it now? [y]es / [n]o`; yes carries on as `fx go 12` |
| **needs info** | `fx: needs info`, the body in the issue format with its gaps marked, and a comment with its questions for the reporter | exits |
| **split** | `fx: split`, and a comment proposing one sub-issue per ask | exits. A person files the sub-issues |
| **not planned** | `duplicate` or `wontfix`, and a comment linking the original | exits. A person closes the issue |

- The rewrite keeps every fact from the body and comments, invents none, and puts the reporter's original text in a collapsed **Original issue** section at the end.
- Nothing reaches GitHub until the verdict is complete, so stopping triage leaves the issue as it was.
- Whatever the verdict, triage ends by printing the issue's URL, so you can open it from the terminal.
- An issue with a live change can't be triaged again.

### fx add

```
fx add "copy branch name button in the workspace header"
fx add "first idea" "second idea"
```

Files each idea as an issue, then triages it as `fx triage` does, and prints the issue number, the verdict and the issue's URL. The title is the idea's first line, cut at a word boundary under 72 characters. The body is the rest of the idea, empty for a one-line idea. Ideas are added in turn. Given exactly one idea in a terminal, when triage ends in needs info, it asks the questions as `fx triage` does, posts the answers and triages again. Given exactly one idea in a terminal, when the final verdict is ready, it asks `Start it now? [y]es / [n]o`; yes carries on as `fx go 12`, and no leaves the issue ready. With several ideas, without a terminal, or when the verdict is not ready, it does not ask. If one fails, factory prints the error, carries on with the rest, and exits `1` at the end. If triage fails, the issue stays filed and `fx issues` shows it as `not triaged`; `fx triage 12` tries again.

In `fx ui`, the command bar at the top of the page, opened with `⌘K` or `N`, does the same.

### fx go

```
fx go 12
fx go 12 --skip-approval
fx go 12 --approve
fx go 12 --yolo
fx go 1 2 3
```

Starts or continues #12's change until it needs you, asking you at each stop. With several issues (`fx go 1 2 3`) it drives them all at once: every line starts with `#N`, each prompt names its issue and is asked one at a time while the others keep working, the first Ctrl-C stops all of them, and the exit code is `130` if interrupted, else `1` if any failed. With no change yet it starts one and takes it from the queue to the merge. With a live change, whether it stopped or was left waiting on you, it carries it on from where it stands.

1. **Triages first** when #12 has no fresh `ready` verdict. On `needs info` with one issue, in a terminal, it asks the questions as `fx triage` does, posts your answers, triages again, and carries on once the issue is ready; answer **later** and it ends there. Any other verdict, and `needs info` without a terminal, under `FACTORY_YES` or with several issues, ends the command there.
2. **Queues** #12 by labelling it `fx: queued`, and makes its change, a branch and a worktree from your current branch. factory never touches your own checkout.
3. **Proposes** it, labelled `fx: proposing`. The proposer reproduces a bug first, then writes the OpenSpec proposal. factory works out the estimate from past costs, and predicts the files and requirements the change will touch. It warns you about any other change in flight that touches the same ones.
4. **Asks** `Approve? [y]es / [o]pen / [r]evise / [d]rop / [l]ater`, after printing the proposal's summary, its estimate and its overlaps, and the pull request's link. The issue is labelled `fx: proposed` and `fx: needs you` while it waits.
   - **open** opens the pull request in your browser and asks again;
   - **revise** asks for your notes, proposes again, and asks again;
   - **drop** does what `fx drop 12` does;
   - **yes** assigns the issue to you and carries on.

When the proposer finds one ask too big for one change, it proposes a split instead. factory labels the issue `fx: split`, comments with the sub-issues in the order to build them, and drops the change.

**`--skip-approval`** doesn't stop at the proposal: the first stop is the merge. factory records the approval as automatic and still prints the proposal's summary and estimate. On a change already waiting for approval, it approves it and carries on. It can't be combined with `--yolo`.

**`--approve`** answers `Approve?` with yes, for an agent or script with no terminal. It still prints the proposal and records a person's approval, not an automatic one, then carries on to the next stop. On a change not waiting for approval it does nothing. It applies to every issue named, and can't be combined with `--skip-approval` or `--yolo`. Without a terminal and without it, `fx go 12` stops at `Approve?`, says to run `fx go 12 --approve` and exits `0`, holding no lock.

The rest of the process, in order:
1. **Build**, labelled `fx: building`. One builder works through the proposal's tasks in the change's worktree.
2. **Checks.** factory runs your checks itself. A failure gets up to `limits.fixes` fix steps (two by default), the last on a stronger tier, before the lead decides.
3. **Verify.** When the change alters behaviour, the verifier drives your app with the verify skill.
4. **Checkpoint**, when `checkpoints` is `after build`: `Go on? [y]es / [o]pen / [r]evise / [l]ater`, after printing the pull request's link. **Open** opens the pull request in your browser and asks again. Revise asks for notes and adds a step that makes them.
5. **Review.** Reviewers that didn't write the change read it. A builder fixes their findings, or the lead waives them with a reason.
6. **Checks and verify again**, after the fixes.
7. **Message.** The scribe writes the Conventional Commit message.
8. **Asks** `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`. **Open** opens the pull request in your browser and asks again. At that moment factory marks the pull request ready for review, prints its link, and labels the issue `fx: ready to merge` and `fx: needs you`. **Revise** asks for your notes, turns the pull request back into a draft and adds a step that makes them; it is marked ready again when the change reaches `Merge?` again. Yes carries on as `fx merge 12`.

Along the way:
- **Questions.** When the lead needs you, it prints the pull request's link, then asks with numbered options and its recommendation marked, or you answer in your own words.
- **A stale proposal.** When the specs a proposal touches change on the base branch, factory proposes it again and asks for your approval again.
- **Failure.** When the lead gives up, factory labels the issue `fx: failed`, prints the reason, and exits `1`. It keeps the worktree for you to look at until you drop it. A stuck proposer or lead doesn't fail the change; it waits, and `fx go` tries again.

**`--yolo`** starts a change for an issue that has none, and builds it straight away. It skips triage, the proposal and your approval, and works without OpenSpec. Checks, verify, review and your merge still apply. It refuses an issue that already has a change.

### fx diff

```
fx diff 12
```

Prints #12's change so far as a git diff, read from its worktree, so you can review it without opening the worktree.

- **Against the base.** The diff runs from the point where the change branched off its base branch, so it shows the change's commits and its uncommitted edits to tracked files, and leaves out what the base branch gained since.
- **Untracked files** are not shown, as with `git diff`.
- **Terminal.** On a terminal, git colours the diff and pages it, as a native `git diff` does. Piped, it is plain text.
- **No change.** A merged, dropped or never-started issue fails with `#12 has no change to diff` and exits `1`.

### fx path

```
cd (fx path 12)
```

Prints the path of #12's change worktree, alone on one line, so you can `cd` or `pushd` into it. The shell's directory cannot be changed from a child process, so the command's output is what you wrap.

- **Plain.** No colour or other text, so the output is safe to use in command substitution.
- **Failed changes** keep their worktree, so their path still prints.
- **No change.** A merged, dropped or never-started issue fails with `#12 has no change` and exits `1`.
- **Missing worktree.** A live change whose worktree directory is gone fails saying so and exits `1`.

### fx costs

```
fx costs
```

Prints what bots spent on each attempt in this project, read from `~/.factory/costs.jsonl`, grouped by issue: each issue's attempts, newest last, then that issue's total in US dollars in bold. The project total in US dollars comes last, also in bold. Each line shows the issue, attempt, stage, role, model, tier, cost, seconds and outcome. Estimates from proposing are not spending, so they are left out of the lines and the total. It writes nothing. With nothing recorded it says so and exits `0`.

### fx merge

```
fx merge 12
fx merge 12 --yes
```

Lands #12's change, once it's ready.

`--yes` answers `Merge?` with yes, for an agent or script with no terminal; it never edits the message and changes nothing else below. Without a terminal and without it, `fx merge 12` stops at `Merge?`, says to run `fx merge 12 --yes` and exits `0`, holding no lock.

1. **Shows the commit message** and asks `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`. **Open** opens the pull request in your browser and asks again. An edited message must still be a Conventional Commit, and is kept. **Revise** asks for your notes, turns the pull request back into a draft and makes them as a builder step, then runs verify, review and the message again before it asks you once more. A revision here is never merged under the old message.
2. **Rebases** the change onto the base branch's current tip on `origin`. A conflict gets a builder step that resolves it, and the change goes through its checks again; one the builder can't resolve waits for you.
3. **Runs the checks again** on the rebased change.
4. **Updates the pull request.** The change and its archived proposal are pushed on the change's own branch, to the draft pull request opened when the change was proposed (or to a new one, if there is none), which is already ready for review from the moment `Merge?` was asked (factory marks it ready first if it is somehow a draft). `fx` prints the pull request's address when it shows you the proposal, the checkpoint and `Merge?`; it keeps the address in the event log.
5. **Merges it.** factory squash-merges the pull request on GitHub with the commit message, ending `Fixes #12`, so the base gets one commit for the change and GitHub closes the issue. If GitHub won't merge it yet (branch protection, a required review or check), factory gives you its address and leaves the change ready to merge; run `fx merge 12` again once it can.
6. **Cleans up.** Only once the pull request has merged does factory record the merge, remove the worktree and the branch, delete the pushed branch, and label the issue `fx: merged`. It then brings your local base branch up to date with `origin`, without overwriting your edits.

### fx drop

```
fx drop 12
fx drop 12 --yes
```

Throws #12's change away: its worktree, its branch and its partial work.

- Asks `Drop #12's change? [y]es / [n]o` first. `--yes` skips the question. Without a terminal and without `--yes`, it says to run `fx drop 12 --yes` and exits `0`, dropping nothing.
- Removes factory's stage labels and `fx: queued`, and leaves the issue open, with its triage.
- The costs stay in the log and the ledger.
- A merged change can't be dropped.

### fx close

```
fx close 12
```

Closes #12 on GitHub as not planned. It stays on GitHub and shows in `fx issues --closed`.

- Asks `Close #12? [y]es / [n]o` first. Without a terminal, it refuses.
- Refuses while #12 has a change, and says to run `fx drop 12` first. It never drops a change.
- Removes `fx: queued` as it closes, so reopening the issue doesn't queue it again.

### fx open

```
fx open 12
```

Opens #12 on GitHub in your default browser. It runs `gh issue view 12 --web`, so it needs no change; `gh` prints the URL when it can't open a browser.

### fx settings

```
fx settings
```

Prints every setting, its value, and the file it comes from: factory's default, the repository's `.factory/settings.jsonc`, your `~/.factory/settings.jsonc`, or your project file. It flags any repository setting you've overridden, and any unknown key as an error. It writes nothing; edit the files to change a setting.

### fx roles

```
fx roles
fx roles builder
```

Lists every role in the order it runs: triager, proposer, builder, verifier, reviewer, lead and scribe, then the init roles, `init-checks` and `init-verify-skill`. Each line shows the role's stage, its tier, the models of that tier in the order tried, and its skills, as settings give them. A last line shows the limits. The builder's tier is `proposer`: it runs on the tier the proposer picked. `fx roles builder` prints one role's definition, its front matter with the tier and skills fx will use, and then its prompt. An unknown role is an error naming the roles. It writes nothing.

### fx ui

```
fx ui
fx ui --port 7777 --no-open
```

Serves factory's web UI from the `fx` binary on `127.0.0.1`, prints its address and opens it in your default browser. Ctrl-C stops it and cancels any bot it runs, as `fx go` does.

- **One file.** The page is compiled into `fx`; nothing is read from disk and nothing is installed.
- **Local only.** It listens on the loopback address, on a free port unless `--port` names one. The address carries a token that is new every start; a page without it gets nothing, so other local pages cannot reach the server.
- **It drives the queue.** While it runs, it starts queued issues in number order, up to `limit` at once (a setting, default 2), and takes each change to its next stop exactly as `fx go` would. It never prompts. A change that needs you waits, labelled `fx: needs you`, until you act on it in the page's agent panel or in a terminal (`fx go`, `fx merge`). A change that stopped mid-step, after a Ctrl-C say, waits too, for Resume in the page or `fx go`. `fx go` in a terminal still works beside it, since only one process can hold a change's lock, so the two never drive the same change.
- **`--no-open`** prints the address without opening a browser, for a headless machine or a second window.

## Why a CLI

- **One binary.** There is no account, service or database to set up.
- **It runs where you work.** `cd` into a repository and run `fx`.
- **It uses what you have.** It needs only `git`, `gh`, your checks and your coding agent, which it reaches over ACP.
- **Nothing to configure.** It comes with one way of working and the skills to go with it.
- **It's safe by default.** It pushes only a change's own branch, after each step once the change is proposed, and never overwrites your edits.

## Who it is for

factory is for a developer or a small team with a GitHub backlog of issues that each fit in one commit. It suits someone who already uses a coding agent and wants to run several changes at once.

It is not a hosted service, a CI system or a chat assistant. For an issue too big for one commit, factory proposes smaller issues for you to file.

## Learn more

- [Concepts](docs/concepts.md): every part of factory, the rules between them, and the settings.

---

<sub>"factory" is a codename for an internal tool.</sub>
