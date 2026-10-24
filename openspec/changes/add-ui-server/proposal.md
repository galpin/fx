## Why

factory's web UI needs a local server inside the `fx` binary that serves the page and, in later changes, the API. Nothing else in the UI can land until `fx ui` starts, serves one page, and opens the browser.

## What Changes

- New command `fx ui`: starts an HTTP server on `127.0.0.1` on a free port (or `--port <n>`), prints its address, opens it in the default browser unless `--no-open`, and runs until Ctrl-C.
- `cargo build` compiles the page and its assets into the binary from `ui/dist/`, so `fx` stays one file with nothing on disk at runtime. This change ships a placeholder page; the real page comes with `add-ui-shell`.
- A session token, random per start, is part of the printed address. The server serves the page only with the token, and every `/api/` request must carry it, so another local page or a DNS-rebinding site cannot drive `fx`.
- The first Ctrl-C stops the server, as it stops any command; the exit code is `130`.

## Capabilities

### New Capabilities

- `ui`: the local web UI server: `fx ui`, its address and token, what it serves and how it stops.

### Modified Capabilities

- `cli`: `fx ui` joins the command list.

## Impact

- `src/main.rs`: a `Ui { port, no_open }` subcommand.
- `src/ui.rs`: the server, the token, the embedded assets.
- `ui/dist/`: a committed placeholder `index.html`.
- `Cargo.toml`: `tiny_http`, `open`, `getrandom`, `mime_guess`, pinned; `ureq` as a dev dependency for the server test.
- `tests/ui.rs`: the server test.
- README.md: `fx ui` in the command table and a section.

## Design references

`docs/design/README.md`: none yet; this change has no visible UI. Inventory: none.

## Fidelity

Nothing to compare: the placeholder page is replaced by `add-ui-shell`.

## Simplicity

Left out: HTTPS, a port file, stopping when the last tab closes, a dev-mode flag (the Vite proxy in `add-ui-shell` needs only `--port` and `--no-open`), and any API route.
