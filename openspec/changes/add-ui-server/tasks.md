## 1. Dependencies and placeholder

- [ ] 1.1 Add `tiny_http`, `open`, `getrandom` and `mime_guess` to `Cargo.toml`, pinned `=x.y.z`, and `ureq` as a dev dependency; `cargo build` succeeds.
- [ ] 1.2 Commit `ui/dist/index.html`, a placeholder page titled `fx`; `cargo build` embeds it.

## 2. The server

- [ ] 2.1 Add `Ui { port, no_open }` to `Command` in `src/main.rs`, documented for `--help`, dispatched to `ui::serve`; `fx --help` lists `ui`.
- [ ] 2.2 In `src/ui.rs`, bind `127.0.0.1:<port>`, make the token, print the address, open the browser unless `--no-open` (printing why if it fails), and serve: `/` with the token → the embedded `index.html`; `/assets/*` → the embedded file with its content type; `/api/*` with the token → `404` for now; wrong or missing token → `401`; anything else → `404`. The loop stops on `out::interrupted()`.
- [ ] 2.3 A port in use fails with a message naming the port and exit `1`.

## 3. Tests and docs

- [ ] 3.1 In `tests/ui.rs`, start `fx ui --no-open --port 0` in the sandbox, read the address from stdout, and check: `/` with the token is `200` HTML, `/` without is `401`, `/api/x` with the header passes the token check, `/nope` is `404`; then stop the process.
- [ ] 3.2 README.md: `fx ui` in the command table and a `### fx ui` section; AGENTS.md unchanged.
- [ ] 3.3 `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-server --strict` all pass.
- [ ] 3.4 Run the design-language check on changed files and fix every error (`just design-check`).
- [ ] 3.5 Compare against the prototype states listed under Fidelity, in Latte and Mocha (none for this change).
- [ ] 3.6 Verify reduced motion and keyboard access (nothing visible in this change).
