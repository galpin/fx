## MODIFIED Requirements

### Requirement: Prompts at every stop

A command SHALL ask the person in the terminal whenever the change needs them, and every prompt SHALL offer **later**. Without a terminal on stdin, a command SHALL NOT prompt; it SHALL stop where the change needs the person and exit `0`. When a command drives several changes, each prompt SHALL name its issue, only one prompt SHALL be shown at a time, and the other changes SHALL keep working while one waits.

#### Scenario: No terminal
- **WHEN** a command reaches a prompt and stdin is not a terminal
- **THEN** it prints what the change waits for and exits `0`

#### Scenario: Two changes stop at once
- **WHEN** `fx go 1 2` runs and both changes reach a prompt
- **THEN** fx asks `#1`'s prompt, then `#2`'s, never both at once, and names the issue in each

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

## ADDED Requirements

### Requirement: Go drives several issues

`fx go` SHALL take one or more issue numbers and drive each issue's change at the same time, without waiting for the first to finish. A failure in one change SHALL NOT stop the others. `--skip-approval` and `--yolo` SHALL apply to every listed issue.

#### Scenario: Start several
- **WHEN** a person runs `fx go 1 2 3`
- **THEN** work starts on all three issues without waiting for #1 to finish
