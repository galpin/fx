## 1. Server

- [x] 1.1 `src/out.rs`: `never_ask()` and its switch in `can_ask`, `choose`, `ask`; a unit test that `choose` returns `None` once set.
- [x] 1.2 `src/settings.rs`: `limit` with default 2, refused below 1; the settings test covers the default.
- [x] 1.3 `src/change.rs`: `Next::name()` returning step, lane and stop names, with a test over every variant.
- [x] 1.4 `src/ui.rs`: `serve` takes `Ctx` by value in an `Arc`, calls `never_ask`, spawns plain threads, holds a `Driver` (limit, threads by issue, started set) with `fill`, `start` and `running`, fills at start and once a minute, and joins its drive threads after the loop.
- [x] 1.5 `src/api.rs`: `GET /api/runs`, `POST /api/limit/:n`, `POST /api/runs/:n/resume`; the queue write calls `fill`.
- [x] 1.6 `tests/ui.rs`: with the scripted triager and shaper, queue #12 through the API and read the runs route until it shows lane `shape`, stop `approve`, the summary and `driven` false; #12 carries `fx: proposed` and `fx: needs you`; `POST /api/limit/3` is reported back; resume on a driven change errors.

## 2. Page

- [x] 2.1 `useRuns`: the limit and runs, refetched with issues on events; `Running.tsx`: the panel with rows, stage bar, state copy, stepper, Resume, and the Queue section moved in from `Issues.tsx` with its open/collapsed default per view.
- [x] 2.2 The needs-you badge on the Agents tab; the reader's running state from the run.

## 3. Docs and checks

- [x] 3.1 README.md: `fx ui` drives queued issues and the `limit` setting; docs/concepts.md's "Who drives a change" notes the server.
- [x] 3.2 `just ui`, commit `ui/dist`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-running --strict` pass.
- [x] 3.3 Run the design-language check on changed files and fix every error.
- [x] 3.4 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 3.5 Verify reduced motion and keyboard access.
