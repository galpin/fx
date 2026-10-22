## Purpose

The local web UI for factory: the `fx ui` server, what it serves, how the browser reaches it, and how it stops. Later changes add the page and the API under it.

## ADDED Requirements

### Requirement: fx ui serves the UI from the binary

`fx ui` SHALL start an HTTP server bound to `127.0.0.1` on a free port, or on the port given with `--port <n>`, and SHALL serve the page and its assets from files compiled into the `fx` binary, reading nothing from disk at runtime. It SHALL print the address, including the session token, on one line as `http://127.0.0.1:<port>/?t=<token>`, and SHALL run until interrupted.

#### Scenario: Start
- **WHEN** a person runs `fx ui --no-open --port 0`
- **THEN** fx prints one line `http://127.0.0.1:<port>/?t=<token>` with a port the OS chose, and a request to that address returns the page with status `200` and an HTML content type

#### Scenario: Port taken
- **WHEN** a person runs `fx ui --port <n>` and port `n` is in use
- **THEN** fx says the port is in use and exits `1`

### Requirement: The browser opens

`fx ui` SHALL open the printed address in the person's default browser, unless `--no-open` is given. Failing to open the browser SHALL NOT stop the server: fx SHALL print why and keep serving.

#### Scenario: No browser
- **WHEN** `fx ui` cannot open a browser
- **THEN** it prints the reason, the address stays printed, and the server keeps running

### Requirement: The session token

The address SHALL carry a token that is random on every start and at least 128 bits. The page (`/`) SHALL be served only when the request carries the token as `?t=`; every request under `/api/` SHALL be served only when it carries the token in the `X-Fx-Token` header or as `?t=`. A request without the right token SHALL get `401`. Static assets under `/assets/` need no token.

#### Scenario: No token
- **WHEN** a request for `/` or `/api/anything` carries no token or a wrong one
- **THEN** the response is `401`

#### Scenario: Token in the header
- **WHEN** a request for `/api/anything` carries the token in `X-Fx-Token`
- **THEN** the token check passes

#### Scenario: Unknown path
- **WHEN** a request with the token asks for a path that is neither the page, an asset nor an API route
- **THEN** the response is `404`

### Requirement: Stopping

The first Ctrl-C SHALL stop the server and exit `130`, as it stops any command.

#### Scenario: Ctrl-C
- **WHEN** a person presses Ctrl-C while `fx ui` runs
- **THEN** the server stops and fx exits `130`
