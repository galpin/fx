# cli Specification

## Purpose
TBD - created by archiving change add-foundation. Update Purpose after archive.

## Requirements

### Requirement: Commands run in a GitHub repository

Every command SHALL run inside a git repository whose `origin` names a GitHub repository, with `gh` available. Anywhere else it SHALL say what is missing and exit `1`.

#### Scenario: Outside a repository
- **WHEN** a person runs `fx issues` in a directory that is not a git repository
- **THEN** fx prints that it must run inside a git repository and exits `1`

### Requirement: Changes are named by issue number

Every command that acts on a change SHALL take the change's issue number and nothing else. One issue SHALL have at most one live change.

#### Scenario: A command takes an issue number
- **WHEN** a person runs `fx go 12`
- **THEN** fx acts on the live change of issue #12

### Requirement: Prompts at every stop

A command SHALL ask the person in the terminal whenever the change needs them, and every prompt SHALL offer **later**, including a prompt that picks among numbered options or takes a line of text. Without a terminal on stdin, a command SHALL NOT prompt; it SHALL stop where the change needs the person and exit `0`. When a command drives several changes, each prompt SHALL name its issue, only one prompt SHALL be shown at a time, and the other changes SHALL keep working while one waits.

#### Scenario: No terminal
- **WHEN** a command reaches a prompt and stdin is not a terminal
- **THEN** it prints what the change waits for and exits `0`

#### Scenario: Two changes stop at once
- **WHEN** `fx go 1 2` runs and both changes reach a prompt
- **THEN** fx asks `#1`'s prompt, then `#2`'s, never both at once, and names the issue in each

#### Scenario: Numbered options
- **WHEN** a prompt lists options by number
- **THEN** it marks the recommended option and offers later beside them

### Requirement: Exit codes

A command SHALL exit `0` when it finished or the change waits on the person, `1` when the change failed or the command refused, and `130` when interrupted. When a command drives several changes it SHALL exit `130` if interrupted, else `1` if any change failed, else `0`.

#### Scenario: Interrupted
- **WHEN** a person presses Ctrl-C twice during a command
- **THEN** fx exits `130`

#### Scenario: One of several fails
- **WHEN** `fx go 1 2` runs and #2's change fails while #1's finishes
- **THEN** fx reports #2's failure with its number and exits `1`

### Requirement: Interrupting stops, never undoes

The first Ctrl-C SHALL ask every running bot to cancel, record each attempt as interrupted with its cost so far, and exit `130`. A second Ctrl-C SHALL exit at once. Nothing already done SHALL be removed.

#### Scenario: Ctrl-C during a bot
- **WHEN** a person presses Ctrl-C once while a bot works
- **THEN** fx cancels the bot's session, records the attempt as interrupted, and exits `130`, leaving the worktree as it was

#### Scenario: Ctrl-C with several changes
- **WHEN** a person presses Ctrl-C once during `fx go 1 2 3`
- **THEN** fx cancels the bots of all three changes, records each as interrupted, and exits `130`

### Requirement: One driver per change

A command that drives a change SHALL hold an OS file lock on the change's lock file for as long as it runs. A second command that would drive the same change SHALL refuse with the holder's process id and exit `1`.

#### Scenario: Two drivers
- **WHEN** `fx go 12` runs and a person runs `fx go 12` in another terminal
- **THEN** the second refuses, naming the first's process id

### Requirement: Output

Output SHALL be plain lines, with colour only for status: green for done, yellow for waiting on the person, red for failure, and dim for detail. It SHALL carry no colour when stdout is not a terminal or `NO_COLOR` is set. When a command drives several changes, every line SHALL start with `#N`, the number of the issue it is about.

#### Scenario: Piped output
- **WHEN** a person runs `fx issues | cat`
- **THEN** the output holds no escape codes

#### Scenario: Several changes
- **WHEN** a person runs `fx go 1 2 3`
- **THEN** all three changes progress at once and every line begins with `#1`, `#2` or `#3`

#### Scenario: One change
- **WHEN** a person runs `fx go 1`
- **THEN** no line carries an issue prefix

### Requirement: Open an issue in the browser

`fx open <issue>` SHALL open the issue on GitHub in the person's default browser by running `gh issue view <issue> --web` for the project's repository. It SHALL NOT need a live change, and SHALL exit `1` with `gh`'s message when `gh` fails.

#### Scenario: Open an issue
- **WHEN** a person runs `fx open 12`
- **THEN** fx runs `gh issue view 12 --web` for the project's repository, which opens issue #12 in the default browser

#### Scenario: gh fails
- **WHEN** `gh issue view` exits non-zero
- **THEN** fx prints `gh`'s error and exits `1`

### Requirement: No subcommand lists issues

`fx` with no subcommand SHALL behave exactly like `fx issues`. `fx --help` and `fx -h` SHALL still print the list of subcommands.

#### Scenario: Bare fx
- **WHEN** a person runs `fx` with no arguments in a repository
- **THEN** fx prints what `fx issues` prints and exits `0`

#### Scenario: Bare fx outside a repository
- **WHEN** a person runs `fx` with no arguments outside a git repository
- **THEN** fx prints that it must run inside a git repository and exits `1`

#### Scenario: Help
- **WHEN** a person runs `fx --help` or `fx -h`
- **THEN** fx prints the list of subcommands

### Requirement: Print a change's worktree path

`fx path <issue>` SHALL print the path of the issue's change worktree on a single line of stdout, with no colour or other text, so a person can run `cd (fx path 12)`. It SHALL need a live change whose worktree directory exists, including a failed change, and SHALL otherwise print a message on stderr and exit `1`.

#### Scenario: Live change
- **WHEN** a person runs `fx path 12` and #12 has a live change
- **THEN** fx prints the change's worktree path and a newline on stdout, nothing else, and exits `0`

#### Scenario: Failed change
- **WHEN** a person runs `fx path 12` and #12's change has failed
- **THEN** fx prints the change's worktree path and exits `0`

#### Scenario: No live change
- **WHEN** a person runs `fx path 12` and #12 is merged, dropped or never started
- **THEN** fx prints `#12 has no change` on stderr, prints nothing on stdout and exits `1`

#### Scenario: Worktree missing
- **WHEN** a person runs `fx path 12`, #12 has a live change, and its worktree directory is missing
- **THEN** fx prints on stderr that #12's worktree is missing, prints nothing on stdout and exits `1`

#### Scenario: Listed in help
- **WHEN** a person runs `fx --help`
- **THEN** the list of subcommands includes `path`

### Requirement: Go drives several issues

`fx go` SHALL take one or more issue numbers and drive each issue's change at the same time, without waiting for the first to finish. A failure in one change SHALL NOT stop the others. `--skip-approval` and `--yolo` SHALL apply to every listed issue.

#### Scenario: Start several
- **WHEN** a person runs `fx go 1 2 3`
- **THEN** work starts on all three issues without waiting for #1 to finish

### Requirement: CLI tests fail rather than hang
A CLI test that runs `fx` through the test sandbox SHALL fail if `fx` has not exited within 60 seconds. The failure SHALL kill `fx` and every process it started, and SHALL report the arguments and the stdout and stderr received so far.

#### Scenario: fx stalls
- **WHEN** `fx` and its scripted agent wait on each other during a test
- **THEN** the test fails after 60 seconds, neither process is left running, and the failure message shows the arguments and any output received

#### Scenario: fx finishes in time
- **WHEN** `fx` exits within the limit
- **THEN** the test receives its exit status, stdout and stderr as before

### Requirement: List closed issues

`fx issues --closed` SHALL list the repository's closed issues, by issue number descending, newest first, in the same table as the open list, and SHALL NOT list open issues. It SHALL list at most 200 issues, and say so when it hits that limit. A closed issue SHALL show no status text, so it is never marked as needing triage or any other action. Without `--closed`, `fx issues` and bare `fx` SHALL list open issues exactly as before. `fx issues --help` and the command's description SHALL mention the option. `fx triage --all` SHALL consider only open issues.

#### Scenario: Closed issues replace the open list
- **WHEN** #5 is closed and #7 is open, and a person runs `fx issues --closed`
- **THEN** the table lists #5 and not #7

#### Scenario: Most recently closed first
- **WHEN** #3 was closed today and #9 was closed last week
- **THEN** `fx issues --closed` lists #9 before #3, because the higher number comes first

#### Scenario: No action on a closed issue
- **WHEN** a closed issue has no triage verdict
- **THEN** `fx issues --closed` shows it without `not triaged` or any command

#### Scenario: Default list unchanged
- **WHEN** a person runs `fx issues` without `--closed`
- **THEN** only open issues are listed, as before

#### Scenario: Triage all ignores closed issues
- **WHEN** a closed issue has no triage verdict and a person runs `fx triage --all`
- **THEN** that issue is not triaged

### Requirement: Show the project's costs

`fx costs` SHALL print the attempts recorded in `~/.factory/costs.jsonl` for the current project, grouped by issue in issue-number order. Each issue's attempts SHALL be ordered by time with the newest last, and each attempt SHALL have one line. Each line SHALL show the issue, attempt, stage, role, model, tier, cost in US dollars, seconds and outcome. Directly after an issue's attempts, it SHALL print one line with that issue's total, in US dollars. The last line SHALL be the total, in US dollars, of the costs on the lines shown. Issue total lines SHALL be bold on a terminal. Estimate lines SHALL NOT be shown or counted. With no attempts recorded, it SHALL print that no costs are recorded and exit `0`. It SHALL write nothing, and piped output SHALL hold no escape codes.

#### Scenario: Attempts listed newest last within each issue
- **WHEN** the ledger holds attempts for the current project and for another project
- **THEN** `fx costs` prints one line per attempt of the current project, grouped by issue with each issue's attempts oldest first, and none of the other project's, and exits `0`

#### Scenario: Fields on each line
- **WHEN** `fx costs` prints an attempt
- **THEN** its line shows the issue, attempt, stage, role, model, tier, cost in US dollars, seconds and outcome

#### Scenario: Total at the end
- **WHEN** `fx costs` prints three attempts that cost $0.50, $1.25 and $0.25
- **THEN** its last line is the total, $2.00

#### Scenario: Total per issue
- **WHEN** the ledger holds two attempts for issue 7 costing $1.25 and $0.50 and one attempt for issue 9 costing $0.25
- **THEN** `fx costs` prints issue 7's two attempts, then a line with issue 7's total, $1.75, then issue 9's attempt, then a line with issue 9's total, $0.25, then the last line

#### Scenario: Estimates ignored
- **WHEN** the ledger holds an estimate line for the current project
- **THEN** `fx costs` prints no line for it and its total does not include it

#### Scenario: Nothing recorded
- **WHEN** the ledger holds no attempts for the current project
- **THEN** `fx costs` prints that no costs are recorded, prints no total and exits `0`

#### Scenario: Listed in help
- **WHEN** a person runs `fx --help`
- **THEN** the list of subcommands includes `costs`

### Requirement: Show the roles

`fx roles` SHALL list every role in the order it runs, one line each, with its stage, tier, models and skills, as merged from settings. The models SHALL be those of the role's effective tier from `tiers`, in the order tried. The init roles SHALL follow in their own section, and a last line SHALL show the limits. `fx roles <name>` SHALL print that role's definition: its front matter with the effective tier and skills, then its prompt. An unknown name SHALL be an error naming the valid roles and exit non-zero. It SHALL write nothing.

#### Scenario: List the roles
- **WHEN** a person runs `fx roles`
- **THEN** it prints triager, proposer, builder, verifier, reviewer, lead and scribe in that order, then a section with `init-checks` and `init-verify-skill`, each with stage, tier, models and skills, then a line with the limits

#### Scenario: One role
- **WHEN** a person runs `fx roles builder`
- **THEN** it prints the builder's front matter, then its prompt

#### Scenario: A project replaces skills
- **WHEN** the project sets `roles.builder.skills` to `["tdd"]` and runs `fx roles builder`
- **THEN** the front matter lists `tdd` alone

#### Scenario: Unknown role
- **WHEN** a person runs `fx roles nobody`
- **THEN** it exits non-zero with an error naming the valid roles

### Requirement: Open issues are listed newest first

`fx issues`, bare `fx` and the `fx ui` issue lists SHALL order open issues as one flat list by issue number descending, newest first, whatever their standing.

#### Scenario: Mixed standing
- **WHEN** #2 is queued, #5 is not triaged and #9 needs you
- **THEN** `fx issues` lists #9, #5, #2, and the `fx ui` backlog and queue each list their issues in that relative order

### Requirement: Issues lists a failed change with fx go

`fx issues` SHALL show a failed change as `failed · fx go N`.

#### Scenario: A failed change
- **WHEN** #12's change has failed
- **THEN** its line says `failed · fx go 12`

### Requirement: Add files and triages an idea

`fx add <idea>...` SHALL file each idea as a GitHub issue and then triage it as `fx triage <n>` does, printing the issue number, the verdict and the issue's URL. The title SHALL be the idea's first line, cut at a word boundary under 72 characters. The body SHALL be the rest of the idea, and empty for a one-line idea. Ideas SHALL be added in turn. When one fails, `fx add` SHALL report it, carry on with the rest and exit `1`. When triage fails, the issue SHALL stay filed and `fx issues` SHALL show it as `not triaged`.

When `fx add` is given exactly one idea, has a terminal, and triage ends in needs info, it SHALL ask each of the triager's questions as `fx triage <n>` does, post the answers as one comment, triage the issue again and print the new verdict. It SHALL repeat while the verdict is needs info. When the person chooses later, it SHALL post nothing and leave the issue filed and needs info. With several ideas, or without a terminal, it SHALL ask nothing.

When `fx add` is given exactly one idea, has a terminal, and the final verdict is ready, including one reached after the person answered the questions, it SHALL ask `Start it now? [y]es / [n]o`. Yes SHALL carry on as `fx go <n>`. No SHALL leave the issue ready. With several ideas, without a terminal, or when the verdict is not ready, it SHALL NOT ask.

#### Scenario: One idea
- **WHEN** a person runs `fx add "copy branch name button in the workspace header"` without a terminal
- **THEN** an issue with that title and an empty body is filed, it is triaged, and fx prints its number, the verdict and its URL without asking `Start it now?`

#### Scenario: A multi-line idea
- **WHEN** a person runs `fx add` with an idea of two lines
- **THEN** the title is the first line and the body is the second

#### Scenario: A long first line
- **WHEN** the idea's first line is longer than 72 characters
- **THEN** the title is cut at a word boundary under 72 characters and the rest of the line starts the body

#### Scenario: One fails
- **WHEN** a person runs `fx add "a" "b"` and triage of "a" fails
- **THEN** fx reports the failure, still files and triages "b", exits `1`, and "a" stays filed and shows as `not triaged` in `fx issues`

#### Scenario: One idea needs info
- **WHEN** a person runs `fx add` with one idea in a terminal and triage ends in needs info
- **THEN** fx asks each question, posts the answers as one comment, triages again and prints the new verdict

#### Scenario: One idea is ready
- **WHEN** a person runs `fx add` with one idea in a terminal and triage ends in ready
- **THEN** fx asks `Start it now? [y]es / [n]o`, and yes carries on as `fx go <n>`

#### Scenario: Ready after answers
- **WHEN** a person runs `fx add` with one idea in a terminal, triage ends in needs info, and the verdict is ready after they answer
- **THEN** fx asks `Start it now?`

#### Scenario: Not starting
- **WHEN** a person answers no to `Start it now?` after `fx add`
- **THEN** the issue stays ready and fx exits `0`

#### Scenario: Several ideas
- **WHEN** a person runs `fx add "a" "b"` and both are ready
- **THEN** fx does not ask `Start it now?`

#### Scenario: Later
- **WHEN** the person chooses later at a question
- **THEN** nothing is posted and the issue stays filed and needs info

#### Scenario: Several ideas or no terminal
- **WHEN** a person runs `fx add "a" "b"`, or runs `fx add` with one idea without a terminal, and triage ends in needs info
- **THEN** fx asks no questions

### Requirement: Close an issue

`fx close <issue>` SHALL ask for confirmation, then close the issue on GitHub as not planned and print that it did. It SHALL need a terminal to ask. It SHALL NOT delete the issue, and SHALL NOT drop a change. If the issue has a live change it SHALL close nothing and fail with a message to run `fx drop <issue>` first. If the issue is queued, it SHALL clear the queued label. A closed issue SHALL NOT appear in `fx issues` and SHALL appear in `fx issues --closed`. `fx remove` SHALL NOT be a command.

#### Scenario: Confirmed
- **WHEN** #7 has no live change and a person runs `fx close 7` and answers yes
- **THEN** #7 is closed as not planned on GitHub and `fx issues --closed` lists it

#### Scenario: Declined
- **WHEN** a person answers no
- **THEN** the issue stays open

#### Scenario: Live change
- **WHEN** #7 has a live change and a person runs `fx close 7`
- **THEN** the issue stays open and the error says to run `fx drop 7` first

#### Scenario: Old name
- **WHEN** a person runs `fx remove 7`
- **THEN** fx reports an unknown command and exits non-zero

### Requirement: Show an issue

`fx show <issue>` SHALL print the issue as plain text: a header with its number, title, state (open or closed), author, created date, labels and URL; then its body; then every comment in order, each with its author and date. It SHALL fetch the issue through `gh`, work for open and closed issues, and NOT need a live change. It SHALL colour status only through the shared output helpers, respect `NO_COLOR`, and stay readable when piped. When the issue does not exist it SHALL say so and exit `1`.

#### Scenario: Show an issue with comments
- **WHEN** a person runs `fx show 12` and #12 has a body and two comments
- **THEN** fx prints the header, the body, then both comments in order with author and date, and exits `0`

#### Scenario: Show a closed issue
- **WHEN** a person runs `fx show 12` and #12 is closed
- **THEN** the header's state reads closed

#### Scenario: No such issue
- **WHEN** a person runs `fx show 999` and no issue #999 exists
- **THEN** fx prints that the issue does not exist and exits `1`

#### Scenario: Piped output
- **WHEN** the output is piped or `NO_COLOR` is set
- **THEN** it carries no colour codes

### Requirement: fx go asks needs info questions

`fx go` with one issue number SHALL, in a terminal, ask the questions of a `needs info` verdict as `fx triage` does, instead of ending at that verdict. Without a terminal, under `FACTORY_YES`, or with several issue numbers, it SHALL ask nothing.

#### Scenario: Needs info in a terminal
- **WHEN** a person runs `fx go 12` and triage finds it needs info
- **THEN** fx shows the questions and carries on once they are answered and the issue is ready

### Requirement: Agents answer prompts with flags

`fx go --approve`, `fx merge --yes` and `fx drop --yes` SHALL answer yes to `Approve?`, `Merge?` and the drop confirmation respectively, with stdin not a terminal and without a pseudo-terminal. Each flag SHALL answer only its own prompt. Without a terminal and without the flag, the command SHALL print how to answer, naming the flag, exit `0` and hold no lock.

#### Scenario: Answer without a terminal
- **WHEN** an agent runs `fx merge 12 --yes </dev/null` and #12 is ready to merge
- **THEN** fx lands the change and exits

#### Scenario: Hint without the flag
- **WHEN** `fx merge 12` runs with stdin not a terminal and #12 is ready to merge
- **THEN** fx prints that `fx merge 12 --yes` lands it, exits `0` and holds no lock

### Requirement: Go --approve applies to every issue

`--approve` SHALL apply to every issue listed on `fx go`, and SHALL NOT be combined with `--skip-approval` or `--yolo`.

#### Scenario: Conflict
- **WHEN** a person runs `fx go 12 --approve --skip-approval`
- **THEN** fx refuses the combination and exits non-zero

### Requirement: Issues as JSON

`fx issues --json`, with or without `--closed`, SHALL print one JSON array on stdout, in the table's order, and nothing else. Each element SHALL have `number`, `title`, `kind` (string or `null`), `phase` (string or `null`), `needs_you` (boolean), `cost` (US dollars, `0` when none) and `pull_request` (URL or `null`). It SHALL hold no escape codes.

#### Scenario: Open issues
- **WHEN** #12 waits for approval and has spent $0.40, and an agent runs `fx issues --json`
- **THEN** the array holds an element with `number` 12, `phase` `proposed`, `needs_you` true and `cost` 0.4

### Requirement: Show an issue as JSON

`fx show <issue> --json` SHALL print one JSON object on stdout with the fields of `fx issues --json` plus `body` and `comments`, each comment `{author, created_at, body}` in order. A missing issue SHALL still say so on stderr and exit `1`.

#### Scenario: Comments
- **WHEN** #12 has two comments and an agent runs `fx show 12 --json`
- **THEN** `comments` holds both in order

### Requirement: Report how the review gate did

`fx gate report` SHALL score the current project's recorded decisions and print one row for each `human` level, `none`, `merge` and `full`, with the decisions, how many were right, false safe and false unsafe, how many are unscored, the hit rate (right over scored) and the false-safe count. It SHALL show the hit rate as `-` when no decision at the level is scored. With no decisions recorded it SHALL print that none are recorded and exit `0`. It SHALL write nothing, call no agent, and piped output SHALL hold no escape codes. If reverts or follow-up issues cannot be read it SHALL warn and score without them.

#### Scenario: Rates per level
- **WHEN** the log holds three `merge` decisions, two scored right and one false safe
- **THEN** the `merge` row shows 3 decisions, 2 right, 1 false safe and a hit rate of 67%

#### Scenario: Nothing scored at a level
- **WHEN** every `full` decision is unscored
- **THEN** the `full` row shows its decisions and a hit rate of `-`

#### Scenario: Nothing recorded
- **WHEN** the log holds no decisions for the project
- **THEN** it prints that no decisions are recorded and exits `0`

#### Scenario: Listed in help
- **WHEN** a person runs `fx --help`
- **THEN** the list of subcommands includes `gate`
