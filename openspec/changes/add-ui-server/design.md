## Context

See proposal.md. `fx` is one synchronous binary: no async runtime outside the ACP client (AGENTS.md), std threads for concurrency, `rust-embed` already embedding `skills/`. There is no HTTP crate in the tree. Ctrl-C is counted by `out::catch_interrupts`; `out::interrupted()` is how every loop notices it.

## Goals / Non-Goals

**Goals:** the smallest server that later changes can add JSON routes and a Server-Sent Events stream to, without changing shape; one binary.

**Non-Goals:** the page itself, any API, HTTPS, remote access.

## Decisions

- **`tiny_http` over a hand-rolled server or `axum`.** It is synchronous (one thread per request, so AGENTS.md's runtime rule holds), small (four transitive crates), and supports streaming response bodies, which the SSE route in `add-ui-events` needs. A hand-rolled server would be about 200 lines of parsing and keep-alive we would own. `axum` needs tokio with `net`, a second runtime.
- **`rust-embed` for the page**, the pattern `skills.rs` already uses, over `include_dir` or `include_bytes!`. `#[folder = "ui/dist/"]`; in debug builds it reads the folder from disk, in release it embeds. `ui/dist/` is committed, so `cargo build` and `cargo install` need only Rust. `mime_guess` picks the content type by extension.
- **`open` crate for the browser** over `std::process::Command` with `open`/`xdg-open`, because it already handles the three platforms.
- **`getrandom` for the token** over reading `/dev/urandom`, because it is portable. 16 bytes rendered as hex. The token is compared with a plain `==`; timing attacks on a loopback token from a browser are not a threat worth code.
- **Token rules.** `/` needs `?t=` so a page without the token cannot even load; `/assets/*` needs none, because `<script src>` cannot send a header and the assets are static; `/api/*` needs the header or the query. The page keeps the token in memory from the URL and sends it as a header.
- **Stopping.** The accept loop uses `recv_timeout` and checks `out::interrupted()` each tick, so the existing Ctrl-C handler stops it. `main` already maps an interrupted run to exit `130`.
- **`fx ui` loads `Ctx`** like every command, so it fails outside a repository the same way and later routes have the project, settings, log and `gh`.

## Risks / Trade-offs

- [Port 0 in tests, fixed port for people] → `--port` defaults to `0`, meaning a free port; the printed line names the port the OS chose, and tests read it.
- [`rust-embed` in debug reads `ui/dist` relative to the manifest at runtime] → fine for development; release embeds. Tests run against whatever `ui/dist` holds.
- [A request thread per connection; a slow client holds a thread] → acceptable for one person on loopback.
