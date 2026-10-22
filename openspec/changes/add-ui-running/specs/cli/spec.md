## MODIFIED Requirements

### Requirement: Prompts at every stop

A command SHALL ask the person in the terminal whenever the change needs them, and every prompt SHALL offer **later**. Without a terminal on stdin, a command SHALL NOT prompt; it SHALL stop where the change needs the person and exit `0`. `fx ui` SHALL NOT prompt either: its changes stop where they need the person and wait for the page. When a command drives several changes, each prompt SHALL name its issue, only one prompt SHALL be shown at a time, and the other changes SHALL keep working while one waits.

#### Scenario: No terminal
- **WHEN** a command reaches a prompt and stdin is not a terminal
- **THEN** it prints what the change waits for and exits `0`

#### Scenario: Two changes stop at once
- **WHEN** `fx go 1 2` runs and both changes reach a prompt
- **THEN** fx asks `#1`'s prompt, then `#2`'s, never both at once, and names the issue in each

#### Scenario: The server reaches a stop
- **WHEN** a change `fx ui` drives reaches `Approve?`
- **THEN** nothing is asked on the terminal, the issue is labelled `fx: proposed` and `fx: needs you`, and the server keeps serving
