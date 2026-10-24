# Proposed architecture (validate against the code)

Simplicity first. Everything below is a starting proposal; the gap analysis should replace any part the existing code does more simply.

## Shape

```
fx ui
  └─ starts a localhost HTTP server inside the fx binary
       ├─ GET /                 → the single-page app (embedded static files)
       ├─ GET /api/...          → JSON reads
       ├─ POST /api/...         → actions
       ├─ GET /api/events       → Server-Sent Events: the event stream
       └─ GET /api/runs/:id/pty → WebSocket, only when the interactive terminal lands
  └─ opens the browser at http://127.0.0.1:<port>/?t=<token>
```

- **One binary.** Front-end build output is embedded at compile time (e.g. `rust-embed` or `include_dir`). No files on disk at runtime.
- **One server.** A small HTTP framework (e.g. `axum` if the CLI already uses `tokio`; otherwise the lightest option that fits). Bind `127.0.0.1` only, on a free port.
- **Open the browser** with a small crate such as `webbrowser` or `open`. Print the URL too, for headless use.
- **Session token.** Generate a random token at start; the page reads it from the URL and sends it on every request. Rejects other local pages and DNS-rebinding tricks. It's three lines and worth it.
- **Shutdown.** Ctrl+C stops the server. Optionally stop when the last browser tab disconnects from `/api/events`.

## Data flow

- **Reads** are plain JSON: issues, queue, runs, a run's diff, a run's OpenSpec files.
- **Live updates** come from one SSE stream of small events (`run.started`, `run.stage`, `run.needs_you`, `run.ready`, `run.merged`, `queue.changed`, `issue.updated`…). The front end keeps a store and re-fetches what an event says changed. SSE is simpler than WebSockets and works through the same server.
- **Actions** are POSTs that call the same functions the CLI commands already call: queue, unqueue, reorder, set agent limit, approve and merge, edit issue, comment, pause/resume.
- **The front end never shells out** and never talks to GitHub directly; the binary owns all access and credentials.

## Front end

- React + Vite + Tailwind + shadcn, TypeScript. Built to static files, embedded in the binary.
- In development: Vite dev server with a proxy to the running `fx ui --dev` server, so the UI hot-reloads.
- The floor is a plain 2D canvas with its own projection, ported from the prototype (`proj`, `drawFloor`, `drawAgent`). No WebGL, no 3D library.
- Diff view: a small renderer for unified diffs to start; a library only if needed.
- Terminal: `xterm.js` when the interactive terminal lands.
- State: a single store fed by the event stream. No global state library unless one is already in use.

## A development fixture

A `--fixture` flag (dev builds only) replays a scripted event stream with no real agents, so every UI state can be reproduced for review and screenshot tests. Port the scenarios from the prototype's simulation.
