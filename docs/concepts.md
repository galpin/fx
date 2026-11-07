# factory's core concepts

A draft to firm up before factory is rebuilt as a real project. [the README](../README.md) says what factory is for. This document names the concepts, the rules between them, and the questions still open. The workers are called bots; the product's name may still change.

factory is opinionated. It ships one way of working, with its skills bundled, and a project can replace a role's skills but not take apart the order of the stages.

## The whole model

A **person** puts **issues** on the **queue**. A queued issue is **proposed** as a **change**: a proposal, an estimate and a predicted footprint. The person **approves** it. A **bot** **builds** it, factory **verifies** it, other bots **review** it, and the person **merges** it as one commit.

```
issue ─▶ triage ─▶ queue ─▶ propose ─▶ approve ─▶ build ─▶ verify ─▶ review ─▶ verify ─▶ message ─▶ merge
         triager   you      proposer   you        builder  factory,   reviewers factory,  scribe      you
                                                           verifier            verifier
```

### A fixed process

**The process is the product.** Every change goes through the same stages, in the same order, with the same rules: triage, queue, propose, approve, build, verify, review, verify, message, merge. Bots cannot skip a stage, reorder them, or grade their own work. factory runs the verification itself, and only a person approves and merges. This is what makes a change trustworthy, whoever or whatever built it. The one exception is **yolo**, which a person sets: it skips triage, the proposal and approval, but never verification, review or the merge.

**The fixed process makes cost trackable.** Every change has the same stages, so the cost of each stage compares across changes. That history is what the estimate is worked out from, and it shows where money goes: proposing, building, fixes or review.

**factory doesn't plan the code.** A coding agent already plans well inside its own session, with the code in front of it. A plan written before anyone reads the code would be guessing, and each step boundary throws away the context the builder has built up. So one **builder** works through the proposal's tasks in one session, and plans the work itself. The proposal's `tasks.md` is the only plan.

What factory adds is what an agent can't give itself:
- **independence:** checks it runs itself, a verify step in the real app, and review by bots that didn't write the code;
- **recovery:** fix steps, a stronger tier, and a lead that decides when something goes wrong;
- **your decisions,** at the points where money is spent.

What varies from one change to the next:

| Fixed by factory | Chosen for each change |
| --- | --- |
| the stages and their order | the proposal and its tasks |
| the three decisions that are yours | the builder's tier |
| verification, review, message, merge | the lead's decisions as the change runs |
| the limits on fixes, trouble and revisions | |
| what counts as evidence | |

The lead's tools never include skipping a stage.

You make three decisions, and each is a point where money is committed:

| You decide | It costs |
| --- | --- |
| **Queue:** "work on this" | a little: proposing |
| **Approve:** "build this design" | most of it: building |
| **Merge:** "this lands" | nothing more |

## Before the build

### Project

A project is one git repository and the GitHub repository its `origin` names. factory keeps its own data outside the repository: the log, transcripts and worktrees. A change adds only code and its OpenSpec proposal.

### Issue

An issue is a GitHub issue. It is the only way work comes in. factory reads and writes issues through `gh`. It keeps no cache: every read goes to GitHub, so a label someone changes counts from the next read.

### Labels

An issue's **kind** and **stage** live on GitHub as labels, not inside factory. Anyone looking at the repository sees where each issue stands, and GitHub's own filters work: `label:"factory: needs you"`. Another machine running factory reads the same state.

**Kind** uses GitHub's default labels wherever one exists. An issue has exactly one:

| Kind | Label |
| --- | --- |
| bug | `bug` |
| feature | `enhancement` |
| performance | `performance` |
| docs | `documentation` |
| chore | `chore` |
| question | `question` |

**Stage** uses factory's own labels. An issue has at most one, and factory replaces it as the issue moves:

| Stage | Label | Set when |
| --- | --- | --- |
| needs info | `fx: needs info` | triage asked the reporter questions |
| parent | `fx: parent` | the issue is too big for one change, so a person explores it |
| ready | `fx: ready` | triage found it clear |
| queued | `fx: queued` | a person queued it |
| proposing | `fx: proposing` | its change is being proposed |
| proposed | `fx: proposed` | its proposal waits for approval |
| building | `fx: building` | its change is being built |
| ready to merge | `fx: ready to merge` | its change is ready |
| failed | `fx: failed` | its change failed |
| merged | `fx: merged` | its change's pull request has merged on GitHub |

"Not planned" uses GitHub's own `duplicate` or `wontfix`. factory leaves closing the issue to a person.

**Needs you** is one extra label, `fx: needs you`. It sits alongside the stage while the change's holder is a person: a proposal to approve, a checkpoint, a question, or a change ready to merge.

When a person **approves** a change, factory assigns the issue to them, so everyone can see who is driving it.

How labels and factory's log relate:
- **Labels are the truth about an issue.** A label a person changes is a decision factory follows:
  - adding `fx: queued` queues an issue;
  - removing `fx: ready` sends it back to triage;
  - changing `bug` to `enhancement` changes its kind.
- **The log holds the detail behind the labels:** each verdict's basis and notes, the change's steps, attempts, findings and costs. The verdict comment on the issue repeats the notes, so another machine can propose from it.
- **Labels move only between stages, never on every step.** The issue's timeline stays readable.
- **`fx init` creates the labels** after asking, since creating labels writes to GitHub. It reuses any of GitHub's defaults the repository already has.

What factory writes to an issue: its labels and assignee, its title when triage replaces it, its body in the issue format, the triage verdict, the sub-issues and body that File and triage writes, and a comment a person asked for. Nothing else.

### Triage

Triage is the **triager's** verdict on whether an issue is clear enough to work on:
- **State:** `ready`, `needs info`, `explore` or `not planned`. `explore` means the issue holds several separate asks; see Explore.
- **Kind:** bug, feature and so on.
- **Summary.**
- **Questions** for the reporter.
- **Title:** a clearer one, only when the reporter's is unclear, misleading or too vague, and only for `ready` or `needs info`.
- **Body:** the issue rewritten into the issue format.

A verdict stands on a **basis**: the body and people's comments at the time of the verdict, after triage's own rewrite. If either changes, the verdict is stale. A change of title does not make it stale.

### Issue format

factory owns one format for an issue's body, defined in the bundled triage skill. There are no issue templates: people write issues however they like, and triage rewrites every `ready` or `needs info` issue into the format. Because factory controls the format, everything after triage can rely on it: the proposer, the estimate, and `fx issues`.

| Kind | Sections |
| --- | --- |
| bug | Summary, Steps to reproduce, Expected, Actual, Environment, Evidence |
| feature | Summary, Outcome, Done when, Out of scope |
| performance | Summary, Measured now, Target, How to measure |
| docs, chore | Summary, Done when |

```markdown
<!-- fx:issue v1 bug -->
## Summary
A reminder is sent twice when a retry overlaps the first send.

## Steps to reproduce
…

## Expected
…

<details><summary>Original issue</summary>

the reporter's text, exactly as written

</details>
```

- **The original stays.** The reporter's first text goes, unchanged, in a collapsed **Original issue** section at the end. Later triages keep it and rewrite only the rest. When triage replaces the title, the reporter's first title goes at the top of that section.
- **Every fact, nothing invented.** The rewrite keeps every fact from the body and the comments. A section triage can't fill says what's missing, and those gaps become its questions.
- **A versioned marker.** The first line names the format's version and the kind, so factory knows a body is in the format and which version to read.
- **People can edit it.** An edit makes the verdict stale, and the next triage rewrites from the edited body.

### Queue

The queue is the issues labelled `fx: queued`: the issues someone has chosen to work on. Queuing a ready issue means "propose this". A person can queue an issue from factory or by labelling it on GitHub. The queue lasts until an issue's change merges or is dropped, or until someone takes the label off.

### Propose

Proposing turns a queued issue into a change a person can approve or turn down. It produces three things:

- **Proposal:** an OpenSpec change, written by the **proposer**. It says why, the design, the tasks, and the spec deltas. For a bug, the proposer first **reproduces** it with the project's verify skill, when there is one. The proposer also picks the builder's tier.
- **Estimate:** a cost range that factory works out from the proposal's size, the tier and the project's past costs. No bot guesses it.
- **Predicted footprint:** the requirements the deltas touch and the files the proposal names.

Instead of a proposal, the proposer can say to **explore this**, when one ask is too big for one change.

### Explore

An issue that is too big for one change is **explored**: a person talks it through in a chat in `fx ui` with the **explorer**, a read-only bot that reads the code and keeps a breakdown of the issue into sub-issues as the talk goes. There are two reasons to explore, and each is caught where it can be judged:

| Explore because | Who sees it | When |
| --- | --- | --- |
| The issue holds several separate asks | the triager | at triage, before the queue |
| One ask is too big for one change | the proposer | at proposing, before approval |

In both cases factory labels the issue `fx: parent` and **leaves a message** that says why and points to Explore in `fx ui`. A person can also start Explore on any issue from its reader. Starting it is refused while the issue has a change; drop the change first. Otherwise factory replaces the issue's stage label with `fx: parent` and rewrites its body into the explore format, keeping an older body under Original issue.

The triager can also leave a hint in its notes, such as "this looks larger than one change, because…". The hint only tells the proposer where to look; the proposer decides.

A **parent** is an issue labelled `fx: parent`. Its **sub-issues** are GitHub sub-issues of it, and each goes through factory as a normal issue: triaged, queued, proposed, built and merged on its own. **fx never triages, queues, proposes or drives a parent.** `fx go` on a parent names its open sub-issues to run instead, and the proposer refuses any issue that has open sub-issues, whatever its labels. A parent never carries `fx: needs you`.

The body of a parent starts with `<!-- fx:issue v1 explore -->` and holds **Outcome** (what is true once every sub-issue has merged), **Decided** (the decisions made in the talk), **Later** and the Original issue section. Sub-issues are not listed in it; GitHub holds them.

#### The breakdown

The breakdown has two lists:
- **Next** holds **drafts**, ordered so each can be verified on its own once those before it have merged. Drafts live only in the chat, as `d1`, `d2`, … Each has a title, a summary and a note on what it depends on or can run beside. They become sub-issues when the person presses **File and triage**.
- **Later** holds lines kept in the parent's body, `l1`, `l2`, …, for after Next. Each has a title and a note. A Later line can move up to Next when its turn comes.

#### The explorer's actions

The explorer changes the breakdown only through actions, in a fenced json block at the end of each reply. The block may be empty. factory applies them in order and changes the breakdown in no other way.

| Action | Does |
| --- | --- |
| `add_issue` | adds an item to Next or Later, at a position or at the end |
| `remove_issue` | removes an item |
| `move_issue` | moves an item within a list or between Next and Later |
| `edit_issue` | changes an item's title, summary or note |
| `set_outline` | sets the Outcome and the Decided list |

What an action may do depends on the item's state:

| Item | Add | Edit | Remove | Move |
| --- | --- | --- | --- | --- |
| Next draft | yes | yes | yes | within Next, or to Later |
| Later line | yes | yes | yes | within Later, or to Next |
| Waiting sub-issue (open, no live change, not queued) | n/a | title and body, held as pending | held as pending | no |
| Queued, running or merged sub-issue | n/a | refused | refused | refused |
| Closed, not merged | n/a | refused: there is no #N | refused: there is no #N | refused |

An action that names an unknown item, or that the item's state forbids, is refused with a reason and the rest still apply. A reply with a missing or malformed block applies nothing. Refusals are shown in the chat and sent to the explorer at the start of the next prompt.

#### File and triage

**File and triage** is the step that turns the drafts into issues. The explorer never writes to GitHub itself, and triage runs inside this step. In order, it:
1. creates each Next draft as an issue with its title and summary and makes it a sub-issue of the parent, in Next order;
2. writes the outline and Later lines to the parent's body;
3. applies the pending edits and removals of waiting sub-issues, a removal closing the sub-issue as not planned;
4. triages each new and each edited issue.

Each pending change is checked again against the sub-issue's state first. One whose sub-issue has since been queued is reported and left unapplied. The first failing step stops filing and is reported in the chat, and issues already created stay filed. The chat stays open, and the explorer's next prompt says what was filed with the new numbers, what was applied, and what was not and why.

#### Sessions and cost

There is at most one explorer session per issue, open across messages. Closing the chat ends it and discards its unfiled drafts, so factory asks first when there are some. Opening Explore again starts a new session; its first prompt gives the explorer the filed sub-issues with their states and the Later lines. A session is written to the cost ledger as one attempt at stage `explore`, role `explorer`. fx never prompts a person to explore a parent again.

#### Exploring from an idea

Someone who knows from the start that a feature is big can skip the issue and **explore from an idea** in `fx ui`, with Explore in the Issues view or the command bar. The explorer talks it through, keeps the breakdown and proposes the parent's title. Nothing is on GitHub until the first File and triage: that creates the **parent** with the title and the outline, labels it `fx: parent`, and files the drafts under it. From then on it is a parent like any other. An exploration closed before it is filed leaves nothing on GitHub, and its cost goes to the ledger with no issue (issue 0).

#### The status

A parent's **status** is worked out from its sub-issues and Later lines, and never stored. A sub-issue is *merged* when it is closed and merged or labelled `fx: merged`, *running* when it has a live change, *queued* when labelled `fx: queued`, and *waiting* otherwise while open. The status reads:
- `Exploring` while the chat is open and nothing is filed;
- counts such as `3 issues · 1 merged · 1 running · 1 queued · 2 later`, with zero counts left out;
- `All merged · close it` when every sub-issue has merged and no Later line is left. fx closes nothing; a person closes the parent.

### Approve

Approval is a change's first **checkpoint**. The person reads the proposal and decides:
- **approve:** the build starts;
- **revise**, with notes: the proposer revises it, and it comes back to be checked again;
- **turn down:** the change is dropped.

A proposal stands on a basis, as a verdict does: the issue, and the specs it touches on the base branch. A stale proposal is written again before it can be approved.

### Yolo

Yolo is a flag a person sets on a change to skip everything before the build: the ready triage, the proposal and the approval. It also works in a repository without OpenSpec. The build's steps, verification, review and the person's merge still apply. The UI marks a yolo change wherever it shows.

## The change

A change is one attempt to turn one issue into one commit. It begins when proposing begins.

- **Branch and worktree:** it has its own branch and worktree, made from a **base** branch. The proposal is the branch's first commit, and setup waits for approval.
- **Status:** `proposing`, `proposed`, `building`, `ready`, `failed`, `merged` or `dropped`. `merged` and `dropped` are final. A `failed` change keeps its worktree and waits on you: `fx go N` shows why it failed and offers to resume it with notes, open it, drop it or leave it, and the UI offers Resume and Drop. A resumed change goes back to the lead if it failed in the build, or to propose if its proposal failed to validate. Resuming is a `resumed` event in the log.
- **Holder:** who the change waits on: a bot, the person, or nobody. A `building` change can be waiting on the person at a checkpoint or a question.
- **Stopped** is not a status. It means the holder is a bot but no process drives the change.

## The build

### Build

The build is one **builder** step. The builder works through the proposal's tasks in one session, on the change's worktree, and ticks them off in `tasks.md` as it goes. It plans the work itself; factory gives it the proposal, the triage notes and the role's skills, and nothing more prescriptive.

### Step

A step is one job for one bot: the build, a fix, a verify step, a review, the message. It has:
- a **name** and a **goal**;
- a **role**, which gives it the role's skills;
- its own **skills**, on top of the role's;
- a **tier** (`cheap`, `standard` or `strong`).

Each try at a step is an **attempt**. An attempt ends in a **report**:
- an **outcome**: `done`, `findings` or `stuck`;
- a summary;
- any **findings** it raised;
- **resolutions** of the findings it was given.

factory acts on the report and never on prose. A report that breaks the rules is sent back once.

Every step has an **origin**, and the UI colours steps by it:

| Origin | Who added it |
| --- | --- |
| `required` | factory: the build, verification, review, message |
| `fix` | factory, after a failed check |
| `lead` | the lead |
| `yours` | the person, at a checkpoint |

### Verification

Verification is everything that proves a change works. factory trusts only evidence it gathered itself or saw gathered, never a bot's word.

| Kind | Who does it | Evidence |
| --- | --- | --- |
| **Check** | factory runs a command: types, lint, tests | the exit code, for the exact worktree it ran on |
| **Verify step** | the **verifier** drives the real app with the project's verify skill | screenshots, output, recordings |

When verification happens:
- **After the build:** full verification, meaning every check and, when the change alters behaviour, a verify step.
- **After the review:** full verification again.

A change's verification is as strong as its best evidence: proven in the real app, then tested, then typechecked only. A change in behaviour needs more than a typecheck.

When a check fails, factory adds a **fix step**. It allows two, and the second runs on a stronger tier. If the check still fails, the lead decides.

### Review

**Reviewers** that didn't write the change read it after full verification. What they say must change becomes **findings**.

### Finding

A finding names a file, a problem and a suggested fix. It stays **open** until it is one of these:
- **fixed** by a step it was handed;
- **waived**, with a reason, by a step or the lead.

A change cannot be ready with open findings.

### Lead

The **lead** runs the change once the build has started. Every time a step finishes, a check runs, or a bot or you answer a question, the lead decides what happens next. It is the change's tech lead: it doesn't write the code, it decides what to do when the code isn't right yet.

**The lead decides by calling a tool.** It never writes free text for something to interpret.

| Tool | What it does |
| --- | --- |
| `run_step(bot, goal)` | starts a step with a bot, such as a fix or a second look |
| `assign_findings(bot, findings)` | hands findings to a bot to fix |
| `waive_finding(finding, reason)` | waives one finding, with a reason |
| `ask_bot(bot, question)` | asks another bot something |
| `ask_you(question, options)` | asks you, and waits |
| `send_to_review()` | moves the change on to review |
| `mark_ready()` | says the change is ready for you to merge |
| `give_up(reason)` | ends the change as failed |

**The tools it is offered depend on where the change is.** This is how the fixed process holds. Nothing checks the lead's decision afterwards; it can only choose from what it was given.

| The change's state | Tools the lead gets |
| --- | --- |
| the build just finished, or reported stuck | everything except `send_to_review` and `mark_ready` |
| verification just failed | `run_step` for a fix, `ask_bot`, `ask_you`, `give_up` |
| verification passed, no review yet | the above, plus `send_to_review` |
| review passed, no open findings, verified since | the above, plus `mark_ready` |
| out of trouble budget | `ask_you` and `give_up` only |

What the lead never gets:
- a way to skip verification or review, or to change the order of the stages;
- a way to overturn a failed check. A check's result is a fact, not an opinion;
- approving, going on past a checkpoint, or merging. Those are commands only you can run.

**Trouble is limited.** The build itself is free. Each fix, waiver or added step after trouble spends from the change's budget (`limits.lead_steps`, six by default). When it runs out, the lead can only ask you or give up. Resuming a failed change gives the lead a fresh budget, with your notes as its trouble.

### Questions and checkpoints

- **Questions.** A question comes with **options** and a **recommended** option. The person can always answer in their own words. An answer names its question and goes to every later step.
- **Checkpoints.** A change stops at a checkpoint for the person to check the work. Approval is the first checkpoint, and every change has it.
  - **After the build:** `checkpoints` is `none` or `after build`. With `after build`, the change stops before review so the person can look at the work. The person can also set it on one change.
  - **At a checkpoint**, the person can:
    - **go on**, with notes for later steps;
    - **revise**, which adds a step of origin `yours` that makes the changes and stops again when done.

### Message

The **scribe** writes the commit message. Every commit factory makes follows [Conventional Commits](https://www.conventionalcommits.org/):

```
fix(delivery): send each reminder once when a retry overlaps

A retry could start while the first send was still in flight, so the
reminder went out twice. Delivery now claims a reminder before sending.

Fixes #12
```

- **Type, from the issue's kind:**

  | Kind | Type |
  | --- | --- |
  | bug | `fix` |
  | feature | `feat` |
  | performance | `perf` |
  | docs | `docs` |
  | chore | `chore` |

  A refactor is `refactor`. A change that breaks a public contract adds `!` and a `BREAKING CHANGE:` footer.
- **Scope:** the capability the proposal's deltas touch, when there is one. A change across several capabilities has no scope.
- **Subject:** what the change does, in the imperative, under 72 characters.
- **Body:** why, in a few lines.
- **Footer:** `Fixes #<issue>`, so the issue closes when the pull request merges. factory adds this itself, with its other trailers.

factory checks the format before the merge and sends a message that breaks it back to the scribe once. A message you give at merge is checked too. The archived proposal goes into the same commit, so a change is still one commit.

## The end

- **Needs you:** everything whose holder is the person: triage questions, proposals to approve, checkpoints, the lead's questions, and changes ready to merge.
- **Merge:**
  1. Rebase the change onto its base on `origin`.
  2. Run full verification again.
  3. Push the change's branch to its pull request, which factory opened as a draft when the change was proposed, make sure it is ready for review (it has been since the change reached `Merge?`; a revise there turns it back into a draft), and squash-merge it on GitHub with the scribe's message and factory's trailers.
- **Drop:** discard the change, its branch and its worktree.

## Commands

**A change is named by its issue number, in every command.** One issue has at most one live change, so `12` is enough. There is no change id to type.

| Command | What it does |
| --- | --- |
| `fx init` | sets up the repository, as a change of its own |
| `fx issues` | your issues, their stage, and what waits on you. Bare `fx` does the same |
| `fx triage 12` | triages #12, then offers to start it if it's ready |
| `fx go 12` | starts #12's change, or carries it on from where it stands, until it needs you |
| `fx go 1 2 3` | drives each issue's change at the same time; every line and prompt starts with its issue, `#N` |
| `fx go 12 --skip-approval` | the same, without stopping at the proposal: the first stop is the merge |
| `fx go 12 --approve` | approves #12's proposal without a terminal and carries on to the next stop |
| `fx go 12 --yolo` | builds #12 now, skipping triage, the proposal and approval |
| `fx merge 12` | merges #12's ready change through a pull request, as one commit. `--yes` answers `Merge?` without a terminal |
| `fx drop 12` | drops #12's change. `--yes` skips the question. The only command that throws work away |
| `fx gate report` | how the review gate did: each recorded decision scored against what you did, with hit rate and false safes per level |
| `fx settings` | each setting and the file it comes from |
| `fx roles` | every role in the order it runs, with its stage, tier, models and skills. `fx roles builder` prints one role's definition |

**The CLI is interactive.** A command drives its change in the foreground, and when the change needs you it asks you there and then:

```
$ fx go 12
  proposing #12 … proposal written · estimate $1.20–$2.10
  Approve? [y]es / [o]pen / [r]evise / [d]rop / [l]ater: y
  building #12 … builder done · checks pass · review: 2 findings
  ? The reviewer flags the retry delay as too short. Recommended: raise it to 5s.
    [1] raise to 5s (recommended)  [2] keep 1s  [3] your own words: 1
  … fixed · checks pass · review clean
  Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater: l
  #12 ready to merge · $1.64 · fx merge 12 when you're ready
```

- **Every stop asks:** approval, a checkpoint (go on or revise), a question, and the merge.
- **Later** exits. The change waits on you, labelled `fx: needs you`, and `fx go 12` asks again.
- **Without a terminal,** a command stops wherever the change needs you and exits. There is no way to approve or answer without one until the server.
- **Exit codes:** `0` when the change merged or waits on you, `1` when it failed, `130` when interrupted.

**Exiting stops the change; it never undoes it.** Ctrl-C and closing the terminal do the same. Everything done so far is already in the log, so nothing is lost:
- the first Ctrl-C asks the agent to cancel, waits a few seconds, records the attempt as `interrupted` with its cost so far, and exits;
- a second kills the agent at once. The attempt is still recorded, though its cost may be short.

What stopping leaves behind:

| Stopped during | What's left | Carrying on |
| --- | --- | --- |
| triage | nothing: the verdict and labels are written only when triage finishes | `fx triage 12` triages afresh |
| proposing | the partial proposal, in the change's worktree | `fx go 12` starts the proposer again, with that proposal in front of it |
| the build, a fix or review | the worktree as the bot left it, with `tasks.md` showing what's done | `fx go 12` reruns the interrupted step in the same worktree |
| a merge | your branch untouched: a merge stops before the squash | `fx merge 12` starts again from the rebase |

The stage label doesn't move: a stopped change is still building, with nothing driving it. `fx issues` shows it as **stopped**, with the command that carries it on. Only `fx drop` discards work.

**One driver per change.** The driving process holds a lock for the change, with its process id. A second command that would drive it refuses and names the holder; a lock whose process has died is cleared.

**When the server comes,** commands become requests to it, and a command follows the change rather than driving it. Exiting then stops following while the work carries on, and stopping the work needs a command of its own.

## Across changes

### Specs

The **specs** say what each capability requires. Each change writes exactly one **proposal**. The proposal is part of the change's diff and is archived when the change merges.

### Footprint

A footprint is what a change touches:
- **Requirements**, from its deltas.
- **Code**, in two forms:
  - **predicted**, from proposing, from the files the proposal names;
  - **actual**, from building, from the diff against the merge-base, including uncommitted and new files.

Two changes **overlap** when their footprints share a requirement or a file. They **conflict** when their branches would not merge. A predicted overlap shows before approval. A change that edits code its proposal never named **strays**, and the review shows it.

### Cost

**Cost** is what bots actually spent, recorded for each attempt in the **cost ledger**, `~/.factory/costs.jsonl`: one file for every project, one JSON object per line.

The **estimate** is the range worked out at proposing. It goes on the `proposed` event: `low`, `high` and the method that made it, or an explicit record that there was no estimate yet. A range also gets its own line in the ledger, so it can be compared with what the change cost. An older `proposed` event that predates this record has no estimate field, which is different from no estimate yet.

```json
{"at":1792504931000,"project":"galpin/mekanoids","issue":12,"attempt":3,"stage":"build","role":"builder","agent":"claude","model":"opus","tier":"strong","usd":1.84,"secs":312,"outcome":"done","fx":"3f9c1ab","tokens":{"input":182000,"output":9400,"cache_read":640000,"cache_write":21000},"model_id":"claude-opus-4-5"}
{"at":1792503667000,"project":"galpin/mekanoids","issue":12,"estimate":{"low":0.9,"high":2.7}}
```

- **A line per attempt,** written when the attempt ends.
- **A line per estimate,** written when a proposal is recorded in a project with five or more merged changes. It holds the time, project and issue, and the `low` and `high` of the estimate in US dollars. A revised proposal adds another, and the newest is the one in force. It is not spending: per-issue cost, totals and the estimate itself ignore it. `jq 'select(has("estimate"))'` picks these lines out.
- **The fx build is on every line.** `fx` is the commit the binary was built from, as a short SHA with `-dirty` appended when the tree had uncommitted changes, or the package version when built without git. Prompts and bundled skills ship inside the binary, so this tells a change in fx from a harder issue. It matches the commit `evals/results.tsv` records. The dirty marker is as of the last build, not of the tree now. An empty `fx` means the line was written before it was recorded.
- **Append only.** Money spent is a fact; a line is never edited or removed.
- **Costs only.** The event log stays the source of truth. Each line points back to it by project, issue and attempt number, and the ledger can be rebuilt from the log. A dropped and restarted issue keeps its attempt numbers counting up, so its two changes' lines stay apart.
- **Time** is `at`, milliseconds since the Unix epoch.
- **Tokens** are what the agent reported for each turn of the attempt, summed. A line has no `tokens` when the agent reported none, rather than zeros. Unlike `usd`, they stay comparable after a price change.
- **The model** is the alias factory asked for, such as `opus`. `model_id` is the exact model the agent ran, recorded only when the agent reports it: `claude-agent-acp` does, on its usage updates. Lines written before `tokens` and `model_id` existed have neither, and still read.
- **One file, across projects,** so it is easy to copy and to analyse with `jq`, DuckDB or a spreadsheet, without factory. It also gives a new project a history to estimate from.

### Gate score

`fx gate report` scores each change's current `human` decision, `none`, `merge` or `full`, from the event log. Nothing is recorded and no run reads the score.

| You did | `none` or `merge` | `full` |
| --- | --- | --- |
| dropped, revised or resumed | false safe | right |
| approved unchanged, merged | right | false unsafe |
| approved unchanged, not merged yet | unscored | false unsafe |
| nothing yet, or only an automatic approval | unscored | unscored |

A revert commit on the base branch, or a `bug` issue other than the change's own, that names the change's issue number or pull request number as `#<number>` within 14 days after the decision turns a right `none` or `merge` into a false safe. `#2510` does not name `#25`. Reverts come from `git log` and issues from `gh` when the report runs; if either cannot be read, the report says so and scores without it.

The report has one row for each level: decisions, right, false safe, false unsafe, unscored, and the hit rate, right over everything scored.

### Event log

Everything that happens is an **event**, appended to one log: `~/.factory/events.jsonl`, a single file for every project, one JSON object per line, like the cost ledger.

- **It is the source of truth.** All of factory's state is a fold of the log, and a change resumes from it in any process. There is no other database.
- **Append only.** Events are never edited; a correction is a new event.
- **Ids, not names.** Every event names its project and issue, and every change, attempt, step, call, question and finding has an id. Events refer to each other by these ids, never by name or position.
- **A person's decisions are events.** Approving, revising, going on, answering and resuming a failed change (`resumed`, with the person's notes) are each logged, so the state folds from the log alone.
- **Labels are written from it.** Labels show a person's decisions on GitHub. When factory reads a label a person changed, it records that as an event, so the log stays complete.
- **The cost ledger is a view of it.** Every cost is an event too. The ledger repeats them in a flat shape that suits analysis, and can be rebuilt from the log. The `attempt_ended` event carries the same `fx` build as its ledger line.
- **Each committing attempt is kept.** When a propose, build or fix attempt makes a commit, its `attempt_ended` event records it as `head`, and fx pins it with the local ref `refs/fx/<n>/<attempt>`, so `git gc` keeps it after `drop` and `merge` delete the branch. Nothing is pushed. Any attempt's diff is `git diff <base_sha> <head>`. `keepAttempts: false` records no `head` and makes no ref. The ledger holds no diff text.
- **A change records where it started.** The `started` event holds the base branch name and `base_sha`, the full commit the worktree was made from. The branch moves and the SHA does not. It is recorded once per change, not on cost lines, so the ledger joins back to the log for it. A change started before this was recorded has an empty `base_sha`.
- **The pull request is in it.** The address of a change's draft pull request is an event, so any `fx` process can show it.
- **Safe to share.** Several `fx` processes append to it at once, so each event is written as one line, under a file lock.

## Roles and skills

A **bot** is one session factory starts on your coding agent, such as Claude Code or Codex. **Agent** means only that software; the workers factory runs are always bots, never agents.

Every bot has a **role**. A role gives the bot a job and the skills it always follows. factory bundles those skills, pinned to a version, so a project works the same everywhere with nothing to install.

Each role is defined in one file compiled into `fx`, `roles/<name>.md`. Its front matter holds the role's `tier`, whether it is `read_only`, whether the project's verify skill is added (`verify_skill`), and its `skills`; its body is the role's prompt. `tier` and `skills` are the factory layer of `roles.<role>` in settings, which a project replaces; the rest stays in the file. `fx roles` lists the merged values, and `fx roles <name>` prints one.

The change roles, in the order they run:

| Role | Its job | Bundled skills |
| --- | --- | --- |
| **triager** | judges whether an issue is clear | `triage-issue` (factory's own, see below), `how`, `principle-minimize-reader-load`, `unslop` |
| **proposer** | writes the proposal and its tasks; reproduces a bug first | `openspec-explore`, `openspec-propose`, `blast-radius`, `sharpen`, `principle-sequence-verifiable-units`, the project's verify skill |
| **explorer** | talks a too-big issue through in `fx ui` and keeps its breakdown; read-only | `openspec-explore`, `blast-radius`, `principle-sequence-verifiable-units`, `triage-issue` |
| **builder** | the build, fix steps, and a merge's conflicts | `openspec-apply-change`, `tdd`, `no-comments`, `principle-fix-root-causes`, `principle-subtract-before-you-add`, `fix-merge-conflicts` |
| **verifier** | drives the real app to prove the change works | the project's verify skill, `control-ui`, `control-cli`, `openspec-verify-change` |
| **reviewer** | reviews what it didn't write | `interrogate`, `ponytail-review`, `thermo-nuclear-code-quality-review`, `deslop`, `blast-radius`, `openspec-verify-change` |
| **lead** | runs the change | `principle-attack-the-premise` |
| **scribe** | writes what people read: the commit message | `technical-writing`, `unslop` |

The init roles, which `fx init` runs:

| Role | Its job | Bundled skills |
| --- | --- | --- |
| **init-checks** | finds the project's checks, read-only | none |
| **init-verify-skill** | writes the project's verify skill | `create-verification-skill`, `control-ui`, `control-cli` |

The bundled set is the one in `skills/manifest.json` today: pstack, cursor-team-kit, ponytail and OpenSpec, with their licences in `NOTICE.md`.

Where the remaining skills go:
- **`fix-merge-conflicts`** is for the builder. When a merge's rebase conflicts, factory adds a fix step to resolve the conflict, then runs full verification.
- **`create-verification-skill`** is for `init-verify-skill`, which writes the project's verify skill as part of the setup change.
- **`openspec-archive-change`** and **`openspec-sync-specs`** are not bundled. factory archives a proposal itself, with the `openspec` CLI, when the change merges. No bot is needed.
- **The `benny` skills** are not bundled. They are written for Slack, a tracker and routing owners. factory has its own triage skill instead.

### The triage skill

Triage decides what gets proposed, so it is worth a skill of factory's own: `triage-issue`, inspired by benny's `triage-issue-reports`. It stays cheap: it reads and it may search, but it never runs code or reproduces a bug. Reproducing is the proposer's job.

What it takes from benny:
- **It reads the whole report** before deciding: the body, every comment and every image attached to them, saved as a file it can open. If an image can't be read, it says so and never guesses what it shows.
- **It uses the evidence already there** before asking for more.
- **It traces the cause, within a limit.** With `how`, it follows the path from the reported action to the result. It doesn't need the root cause. It needs enough to tell a bug from intended behaviour, and to tell the proposer where to look. It labels facts and guesses separately.
- **It classifies:** bug, performance, feature, question or chore. When it can't tell a bug from a feature, it asks one focused question.
- **It spots several asks in one issue.** It gives the verdict `explore` with the reason, and a person breaks the issue down in Explore. It doesn't judge whether one ask is too big; that needs design, so it is left to the proposer, with at most a hint in the notes.
- **It checks for duplicates:**
  - open issues that report the same thing;
  - merged commits and open PRs that already fix it;
  - long-closed issues, which are leads for a regression, not duplicates.

  A confident duplicate is `not planned` and links the original. A possible one is linked as uncertain.
- **It prefers asking to guessing.** One verdict comment, short, leading with the outcome. No progress notes, and no guessed cause in a title.

What factory adds:
- **Ready means buildable:** every section of the issue format for its kind is filled.
- **Questions come with options**, and the one the triager recommends.
- **Rewriting into the issue format** keeps every fact, including those from comments, and invents none, with the original kept in a collapsed section.
- **Notes for the proposer:**
  - the traced path;
  - related issues and commits;
  - facts and guesses, kept apart.

  These go in the verdict, so proposing starts where triage stopped.

What it leaves out from benny: Slack thread rules, owner routing and pings, the tracker adapter, filing tickets, and the follow-up window.

A project **replaces** a role's skills with `roles.<role>.skills`, so it can drop bundled ones. A skill name is looked up in the project's `.claude/skills/`, `.cursor/skills/`, `.agents/skills/` and `skills/` first, then among the bundled skills, so a project's `tdd` replaces the bundled one. A role must keep every skill its prompt names in backticks, or settings fail to load.

## Settings

Settings belong to the repository. Three files layer over factory's defaults, and each overrides the ones before it:

| Layer | File | Whose |
| --- | --- | --- |
| Repository | `.factory/settings.jsonc`, committed | the team's |
| User | `~/.factory/settings.jsonc` | yours, for every repository |
| Project | `~/.factory/<owner>__<name>/settings.jsonc` | yours, for this repository |

```jsonc
// .factory/settings.jsonc
{
  "setup": "npm ci",
  "checks": {                          // in order; the first failure stops them
    "types": "npm run typecheck",
    "test": "npm test"
  },
  "verify": "verify-reminders",        // the project's verify skill
  "roles": {
    "builder":  { "skills": ["tdd", "our-conventions"] },  // replaces the bundled skills
    "reviewer": { "tier": "strong" }
  },
  "limits": {
    "fixes": 2,                        // fix steps for a failing check, the last on strong
    "lead_steps": 6,                   // lead calls that may run a step
    "files": 20,                       // changed files above which a change needs at least a merge review
    "lines": 600                       // changed lines (added plus removed) above which it does
  }
}
```

```jsonc
// ~/.factory/settings.jsonc
{
  "checkpoints": "none",
  "keepAttempts": true,                // pin each propose, build and fix commit under refs/fx
  "limit": 2,                          // how many changes fx ui drives at once
  "agents": { "claude": { "command": "npx -y @agentclientprotocol/claude-agent-acp@0.89.1" } },
  "tiers": {
    "cheap":    ["claude/haiku"],
    "standard": ["claude/sonnet"],
    "strong":   ["claude/opus"]
  }
}
```

- **Natural homes.** `setup`, `checks`, `verify` and `roles` belong to the repository. `agents`, `tiers`, `checkpoints`, `keepAttempts` and `limit` are yours. `limits` can go in either.
- **Overriding the team.** `fx settings` shows each value and its file, and flags any repository key you've overridden.
- **Merging and errors.** Objects merge key by key, and anything else replaces what's beneath it. That includes `roles.<role>.skills`: a project that sets it drops the bundled skills it leaves out. factory's own layer holds each role's `tier` and `skills` from `roles/` and the `limits`; `roles.builder.tier` is an error, since the proposer picks it. An unknown key is an error.
- **Seeing it.** `fx settings` goes one level deeper for `roles` and `limits`, showing each role's `tier` and `skills` and each limit with its file.

## Rules that must hold

1. One issue has at most one live change, and one change has one branch, one worktree and one commit.
2. factory pushes only a change's own branch, after each step once the change is proposed, and never overwrites the person's edits.
3. Only a person queues, approves, answers, goes on past a checkpoint, and merges.
4. Nothing is built before a person approves a proposal that is not stale, unless the change is yolo.
5. Bots report through structured results. The lead moves the work on, using only the tools the change's state offers it; other bots never chain themselves.
6. Only verification factory ran or saw counts, and only for the worktree it ran on.
7. Every decision a bot makes is in the log with its reason: a waiver, a lead's decision, a skipped step.
8. Every loop is bounded: report retries, revisions, fixes and the lead's trouble budget.
9. A finished change ignores late events.
10. A command names a change only by its issue number.

## Old names

| Prototype | Now |
| --- | --- |
| start | approve |
| workflow, pipeline, planner | gone: one build step works through the proposal's tasks |
| guardrail | required |
| gate, final gate | check, full verification |
| run (an attempt) | attempt |
| pass / issues / blocked | done / findings / stuck |
| fixed / dismissed | fixed / waived |
| decisions (on findings) | resolutions |
| the lead's calls: continue / act / ask / abandon | the lead's tools: `waive_finding`, `assign_findings` and `run_step`, `ask_you`, `give_up` |
| swarm | gone, for now |
| pause, hold | checkpoint |
| continue at a pause | go on |
| standing skills: builders, reviewers | roles |
| `gate`, `pause`, `standing`, `agents.backends` | `checks`, `checkpoints`, `roles`, `agents` |
| message writer | scribe |

## What the prototype got wrong

These are accidents of building fast, not concepts to carry over. The concepts above correct the first three.

- **Strings stand in for identities.** Magic names like `"plan"`, `"gate/<step>"` and `"revise-1"` are used as ids, and a swarm member is spotted by a `/` in its name.
- **Order stands in for links.** An answer belongs to "the call at index N", and a call records "after N runs".
- **`waiting` means two things.** The holder is now its own field.
- **The server builds the UI's shapes.** The contract should serve the domain, and the UI should build its own view.
- **Footprints read git every time they're asked.** Conflicts count only committed work, and the cost on a large repository is unmeasured.

## Decided

- OpenSpec is required, apart from yolo.
- factory is one CLI and a server that embeds the UI.
- No generated plan. One builder works through the proposal's tasks and plans the work itself. Revisit only if the eval cases show planned steps beat it on pass rate or cost.
- factory is opinionated: skills are bundled, and a project replaces them.
- Commands name a change by its issue number, never by a change id.
- The CLI is interactive: it asks you at every stop, and exiting stops the change. Only `fx drop` undoes one.
- All state lives in one append-only event log, `~/.factory/events.jsonl`, across every project.
- Costs go in one append-only ledger, `~/.factory/costs.jsonl`, across every project.
- The workers factory runs are **bots**. "factory" is the codename: the place the bots work, fine for an internal tool.

## Still to decide

1. **Who drives a change.** The one `fx` process that holds the change's lock (see Commands), either `fx go` in a terminal or `fx ui`, which drives queued issues up to its `limit` and never prompts. Whether the CLI's commands become requests to the server is still open.
2. **Log growth.** One file for every project grows without end, and every process folds all of it. When that gets slow: snapshots of the folded state, or one file per year.
3. **Check freshness.** Fingerprint the worktree, so an unchanged tree doesn't rerun its checks.
4. **Two machines, one issue.** Labels and the assignee show that someone is driving a change, but they don't lock it. Should factory refuse to propose an issue that is assigned to someone else?
5. **The order of the queue.** Labels hold no order. Keep the order in the log, or use a GitHub Project board?
6. **Estimates before history.** The ledger holds every project's costs, so a new project can borrow them. Still open: how much other projects' history should count, and when to show no estimate at all.
7. **The product name.** The codename is "factory", with `fx` as its command, because it names the environment rather than a bot. The bots keep their name whatever the product is called. Notes for the search so far:
   - **Wanted:** a very short command, ideally two letters, like `oz`. `fx` gives factory one.
   - **A place, not a character.** The product is the environment the bots work in, not a bot. Personas belong to the bots. "factory" follows this rule; it is only a codename because of the clash below.
   - **Clash:** Factory.ai is a coding-agent company whose agents are Droids, so "factory" cannot be a public name.
   - **Avoid:** "bot" in the name, because the bots already carry it.
   - **Ruled out:**
     - Marvin and marv, too close to PrefectHQ's Marvin, an agentic AI framework.
     - Oz and the other Oz names, already used.
     - hq, already used by HyperQueue and others.
     - Any name that borrows a character, such as Marvin the Paranoid Android or Bob the Builder.
8. **Extras.** Whether the proposer may switch on a few named extras for one change, such as a race between two builders or an extra reviewer skill. Add one only when a real change needed it.
