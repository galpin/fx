## ADDED Requirements

### Requirement: The shell routes

`POST /api/runs/:n/shell` SHALL start a login shell on a pseudo-terminal in the live change's worktree unless one still runs, and SHALL return the worktree path. `GET /api/runs/:n/shell` SHALL stream, as Server-Sent Events, what the shell printed so far, then each chunk as a `data` event holding a JSON string, then one `exited` event with the code when it ends. `POST /api/runs/:n/shell/input` SHALL write `data` to the shell. `POST /api/runs/:n/shell/resize` SHALL set its `cols` and `rows`. Input and resize SHALL refuse an issue without a running shell. Every shell SHALL end when the server stops.

#### Scenario: A command and an exit
- **WHEN** the shell is open, `echo fx-$((40+2))\r` is written and then `exit 7\r`
- **THEN** the stream carries `fx-42` and then an `exited` event with code 7, and further input is refused

## MODIFIED Requirements

### Requirement: The Terminal tab

The workspace's Terminal tab SHALL show the change's shell in xterm.js on the code surface, themed from the tokens in both themes, fitted to the tab, with the worktree path in the header. It SHALL keep the shell across tab switches. When the shell ends the header SHALL say so with the exit code and offer a New shell.

#### Scenario: Run the tests
- **WHEN** the person types `cargo test` and presses Enter
- **THEN** the output appears as it is printed, with the shell's own colours

## REMOVED Requirements

### Requirement: The exec route

**Reason**: a shell on a pseudo-terminal replaces running one command at a time.

**Migration**: none; the route was only used by the Terminal tab.
