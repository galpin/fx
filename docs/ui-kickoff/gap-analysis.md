# Gap analysis: `fx ui`

What the prototype needs, where the code has it, and what is missing. Written against commit `ebdcbbe` on `feature/ui`.

## 1. The CLI today

**One crate, one binary.** `Cargo.toml` is a single package `factory` with one `[[bin]]`, `fx`, at `src/main.rs`. No workspace, no library crate. Sixteen modules, 12k lines:

| Module | Job |
| --- | --- |
| `main.rs` | clap `Command` enum and dispatch in `run`; `Ctx` (project, settings, log, gh); `go_all` runs one std thread per issue |
| `drive.rs` | `go`, `diff`, `path`, `merge`, `drop`; the `drive` loop; `Steps` with one method per stage |
| `change.rs` | `fold`: events of one change → `Change { next: Next, … }`, the state machine |
| `log.rs` | `Event` enum, `Record`, `Log` over `~/.factory/events.jsonl` and `costs.jsonl`; `current`, `live` |
| `gh.rs` | `Gh`: every GitHub read and write through the `gh` CLI; `Phase` labels; `Issue`, `Pull` |
| `merge.rs` | `Steps::merge` (the `Merge?` stop), `land`, `finish`, `publish` (draft PR after each step) |
| `bot.rs` | `run`: one attempt on the first model of a tier; records `AttemptStarted`/`AttemptEnded` |
| `acp.rs` | `converse`: one ACP session on a current-thread tokio runtime; transcript writer |
| `project.rs` | `Project`: repo root, `owner/name`, home dir, worktree, transcript and lock paths |
| `issues.rs` | `fx issues`: `standing` orders needs-you, in flight, queued, rest |
| `triage.rs` | the triager, verdict basis, issue format marker |
| `settings.rs` | layered JSONC settings, `deny_unknown_fields` |
| `out.rs` | coloured output, `choose`/`ask` prompts on stdin, Ctrl-C counter |
| `skills.rs` | bundled `skills/` embedded with `rust-embed`, written out under `~/.factory/skills/<hash>` |
| `report.rs`, `init.rs` | bot report shapes; `fx init` |

**Where `fx ui` lives.** A `Ui { port, no_open }` variant on `Command` in `src/main.rs:35`, dispatched from `run` to a new `src/ui.rs` (or `src/ui/` with `server.rs` and `api.rs` if it passes 1k lines). `Ctx::load` gives it project, settings, log and gh as it gives every command.

**Async runtime.** None outside ACP. `acp::converse` builds a `current_thread` tokio runtime per bot (`src/acp.rs:67`) with features `rt`, `macros`, `time` only; no `net`. Concurrency is std threads: `main::go_all` spawns a scoped thread per issue and each `drive` blocks in it. AGENTS.md: "no async runtime outside the ACP client". The server must be synchronous.

**Dependencies** (all pinned `=x.y.z`): `agent-client-protocol`, `anstream`, `anstyle`, `anyhow`, `clap`, `ctrlc`, `jsonc-parser`, `rust-embed`, `serde`, `serde_json`, `tokio`. Dev: `libc`. No HTTP crate of any kind in `Cargo.lock` (no `hyper`, `axum`, `tiny_http`, `httparse`), no `rand`, no `open`/`webbrowser`. `rust-embed` is already there and already embeds a folder.

**Build and release.** `just build` / `just release` / `just check` (fmt, clippy `-D warnings`, test, `openspec validate --all --strict`). Install is from source: `cargo install --path . --locked`, or `uv tool install git+…` through `pyproject.toml` (maturin, `bindings = "bin"`). There is no `.github/workflows/`; `just check` is the CI. Release profile: LTO, one codegen unit, stripped. Node is already a dev requirement (the `openspec` CLI, 1.10.0, is a node tool); it is not an install requirement.

**Tests.** `tests/sandbox/mod.rs` builds a repo with a fake `gh` (`examples/fake_gh.rs`, JSON store, bare origin for merges) and a scripted ACP agent (`examples/fake_agent.rs`). `tests/*.rs` run the real `fx` binary against them. Nothing touches the network.

## 2. Domain mapping

The CLI's model, in one paragraph. An **issue** is a GitHub issue; its **kind** and **stage** are labels (`gh::Phase`). A **change** is one attempt at one issue: a branch `fx/<n>-<slug>`, a worktree at `~/.factory/<owner>__<name>/worktrees/<n>`, and a run of events in `events.jsonl` from `Started` to `Merged` or `Dropped`. The change's state is `change::fold` over those events, giving `Next`: what happens next. A **driver** is any `fx` process holding the change's file lock and looping `drive::drive`. Prompts to the person are terminal prompts inside that loop.

### Core lookups the UI needs

| Need | Where it lives today |
| --- | --- |
| Issues and their source | GitHub through `gh`, no cache: `Gh::list` (`src/gh.rs:150`, open issues, 200 most, fields number/title/url/body/comments/labels), `Gh::view` (`:163`) |
| Issue standing (needs you / in flight / queued / rest) | `issues::standing` (`src/issues.rs:119`): `fx: needs you` label → needs you; `log::live` → in flight (running if `Project::driven`, else stopped, or failed by label); `fx: queued` → queued |
| The queue | The `fx: queued` label, nothing else (`gh::Phase::Queued`; `drive::start` sets it at `src/drive.rs:296`). **No order is stored** (docs/concepts.md "Still to decide 5") |
| Agent / run lifecycle and states | `change::Next` (`src/change.rs:11`): `Shape`, `Approve`, `Build`, `Step`, `Checks`, `Verify`, `Checkpoint`, `Review`, `Lead`, `Ask`, `Message`, `Merge`, `Failed`, `Gone`. Bot attempts: `Event::AttemptStarted/AttemptEnded` with `Stage` (`src/report.rs:17`) and `Outcome` |
| Pipeline stages | Three overlapping vocabularies: `report::Stage` (what a bot did), `change::Next` (what runs next), `gh::Phase` (the label). The fixed order is in docs/concepts.md: shape → approve → build → checks → verify → checkpoint → review → message → merge |
| Concurrency limit | **Missing.** `fx go 1 2 3` drives every listed issue (`main::go_all`); nothing counts running changes or caps them |
| Worktrees | `Project::worktree(n)` (`src/project.rs:32`); made in `drive::start`, removed in `drive::remove_worktree` |
| Diffs | `drive::diff` (`src/drive.rs:168`): `git diff <merge-base base HEAD>` in the worktree, written straight to the terminal via `git::show`. The UI needs the text: run `git::git(worktree, ["diff", fork])` and `["diff", "--numstat", fork]` instead |
| OpenSpec change folder per run | `Change.proposal` (from `Event::Shaped`) names it: `<worktree>/openspec/changes/<proposal>/` with `proposal.md`, `design.md`, `tasks.md`, `specs/**/spec.md`. Only the builder reads it today (`src/drive.rs:624`); `openspec validate` runs on it in `Steps::shape` |
| Terminal / process handling | No PTY. Each attempt writes a transcript, `Project::transcript(n, "<attempt>-<stage>")` (`src/project.rs:36`), as the agent streams (`acp::record`); checks write `checks.log`. Bots are ACP child processes; a Ctrl-C cancels every running session through one process-wide counter (`out::INTERRUPTS`, `acp::interrupt`) |
| Merging | `Steps::merge` (`src/merge.rs:14`) labels `fx: ready to merge` + `fx: needs you`, marks the PR ready and asks `Merge?`; `land` (`:57`) rebases onto `origin/<base>`, reruns checks, archives the proposal, pushes, squash-merges via `gh pr merge`, `finish` records `Merged` and removes the worktree |
| Events or logs for an event stream | `~/.factory/events.jsonl`: every state change, one JSON line, appended under a file lock by whichever process did it (`log::append_line`). `Log::records` reads the whole file. The log is the event stream; a server that tails the file sees what every `fx` process does |
| Cost | `log::costs` + `drive::spent(n)`; `drive::estimate` for the approval |
| Repo name | `Project::repo`, `owner/name` |

### Feature inventory rows

| ID | Feature | Source in code |
| --- | --- | --- |
| S1 | Header | Repo name = `Project::repo`. Rest is front end |
| S2 | Issues ⇄ Agents transition | Front end only |
| S3 | Keymap | Front end only |
| S4 | Theme | Front end only; `localStorage` |
| S5 | Needs-you badge | Count of live changes whose `Next` is `Approve`, `Checkpoint`, `Ask` or `Merge` (`change::fold`); matches the `fx: needs you` label the same stops set |
| S6 | Activity pane | Records appended to `events.jsonl` since the page opened, rendered per `Event` variant (as `drive::history` does for the lead) |
| I1 | Backlog list | `Gh::list`. **Missing fields:** author, created date, comment count. Add `author`, `createdAt` to `gh::FIELDS` (`src/gh.rs:141`); comment count is `comments.len()`. Labels come as names only (no colours) |
| I2 | Reader | `Issue.body` and `Issue.comments` from the same call. Markdown rendering: missing, front end. Triaged bodies carry the `<!-- fx:issue v1 kind -->` marker and a collapsed "Original issue" `<details>` (`src/triage.rs:10`); render as is |
| I3 | Queue / Remove from queue | `Gh::label(n, Some(Phase::Queued), false, &[], &[])` and `Gh::label(n, None, …)` (`src/gh.rs:187`). Removing the label on an issue with a live change is a drop, not an unqueue (`drive::drop`) |
| I4 | Inline edit of title and description | Body: `Gh::edit_body` (`src/gh.rs:173`). Title: **missing**, one more `gh issue edit --title` arm. An edited body makes the triage verdict stale by design (`triage::basis`; `fx issues` shows "stale") |
| I5 | Comment composer | `Gh::comment` (`src/gh.rs:169`) |
| I6 | Running / Merged state in the reader | `log::live` and `Phase::Merged` label; the link goes to the run |
| Q1 | Running rows | Live changes from `Log::records` grouped by issue (as `issues::events_by_issue`), folded with `drive::current`; title from `Gh::list`; needs-you first as `issues::standing` orders |
| Q2 | Agent limit stepper | **Missing** (see Concurrency). Needs a setting or server state |
| Q3 | Next queued issue starts automatically | **Missing.** Nothing schedules; a person runs `fx go`. The server would call `drive::go(ctx, n, false, false)` on a thread when a slot frees. Note `go` triages first when there is no fresh `ready` verdict (`src/drive.rs:157`) and stops on any other verdict, which is right: that issue leaves the queue with `fx: needs info` |
| Q4 | Queue list with reorder | List: issues labelled `fx: queued` with no live change. Order: **missing** |
| A1 | One lane per stage | From `change::Next`, see question 4 for the lane set |
| A2 | Swarms, trails, needs-you depth | Needs-you from `Next` as S5. Progress within a stage: **not available**; only attempt start/end. The build lane could read ticked boxes in `tasks.md` (W3) |
| A3 | Label rule | Front end |
| A4 | View toggle | Front end |
| A5 | Queue card fly-in | Triggered by a `Started` event for a queued issue |
| A6 | Accessible agent list | The same data as Q1 |
| A7 | Which states count as needs you | `Next::Approve` (proposal to approve), `Next::Checkpoint` (`Go on?`), `Next::Ask` (the lead's question with options and recommended), `Next::Merge` (ready). `Next::Failed` needs a drop. Outside a change, `fx: needs info` on an issue is the reporter's turn, not yours |
| W1 | Panel: status, stages, latest message | Status from `Next`; latest message = `summary` of the last `AttemptEnded`, or the step line while an attempt runs (`AttemptStarted` with no end). For `Ask`, the question itself |
| W2 | Panel ⇄ workspace morph | Front end |
| W3 | Spec tab | Read the proposal folder from the worktree (above). Tasks progress: count `- [x]` vs `- [ ]` in `tasks.md`. Missing until `Shaped` |
| W4 | Changes tab | `git diff` and `--numstat` against the merge base, in the worktree. Untracked files are not shown, as `fx diff` documents. Refresh: no event fires while a builder edits (an attempt is minutes long), so poll while an attempt is open |
| W5 | Terminal tab | Read-only: the transcripts (`transcripts/<n>/<attempt>-<stage>.log`, `checks.log`). Interactive shell and pause: **missing**; see risks |
| W6 | Approve and merge | Two distinct actions in factory. Approve = `Event::Approved { automatic: false }` + `Gh::assign_me` (`Steps::approve`, `src/drive.rs:575`). Merge = `merge::land` (`src/merge.rs:57`), today reachable only through the `Merge?` prompt loop |
| W7 | Change summary | `git diff --numstat` |
| W8 | Issue number links back | `Issue.url` |
| E1 | Inbox-zero cat | Front end; nothing running and nothing queued |

### Decisions the person makes, and the events they become

Every stop in `drive` is a prompt in `Steps` that, on an answer, appends one event. The UI must append the same events, then drive again:

| Stop | Today | Event to append | Then |
| --- | --- | --- | --- |
| `Approve?` yes | `Steps::approve` | `Approved { automatic: false }` | `Gh::assign_me`, drive |
| `Approve?` revise | `Steps::revise` | `Revised { notes }` | drive (shapes again) |
| `Approve?` drop | `drive::discard` | `Dropped` (+ worktree removal, labels cleared) | |
| `Go on?` yes | `Steps::checkpoint` | `WentOn { notes }` | relabel without needs-you, drive |
| The lead's question | `Steps::ask` | `Answered { question, answer }` | relabel, drive |
| `Merge?` yes | `Steps::merge` → `land` | none; `land` records `Merged` | |
| `Merge?` edit message | `merge::edit` ($EDITOR) | `Messaged { message }` after `drive::conventional` | |
| `Merge?` revise | `Steps::revise` + `mark_pull(false)` | `Revised { notes }` | drive |
| `fx drop` | `drive::drop` | `Dropped` | |

## 3. The API

Everything below `/api` is JSON, bound to `127.0.0.1`, behind the session token. Reads call the functions in section 2; writes append events or call `gh`, then re-drive.

| Method, path | Does |
| --- | --- |
| `GET /` and assets | The embedded app |
| `GET /api/issues` | `Gh::list` plus, per issue, its standing and live-change summary. One call feeds the backlog, the reader, the queue and the running list |
| `GET /api/runs/:n` | The folded change: `next`, lane, needs-you detail (question, options, proposal summary, estimate, commit message), attempts with summaries and cost, pull URL, driven or stopped, tasks done/total |
| `GET /api/runs/:n/spec` | The proposal folder's files, as text |
| `GET /api/runs/:n/diff` | The unified diff and the numstat |
| `GET /api/runs/:n/transcript` | The transcripts, latest last, as text |
| `GET /api/events` | Server-Sent Events: each record appended to `events.jsonl` since the connection opened, plus `issues.changed` after any write the server made to GitHub |
| `POST /api/issues/:n` | `{ title?, body? }` → `gh issue edit` |
| `POST /api/issues/:n/comments` | `{ body }` → `Gh::comment` |
| `POST /api/issues/:n/queue` and `DELETE` | Add or remove `fx: queued`; `DELETE` on a live change refuses (use drop) |
| `POST /api/runs/:n/decide` | `{ action: approve \| revise \| drop \| go_on \| answer \| merge \| message \| resume, notes?, answer?, message? }` → the event in the table above, then drive on a thread |
| `POST /api/limit` | `{ limit }` → the server's agent limit |

Twelve routes. Not included: a PTY WebSocket (W5 interactive), pause, reorder, a per-issue detail route (the list carries body and comments), and any GitHub read the page could get from `/api/issues`.

**The server.** A thread-per-connection HTTP/1.1 server. `tiny_http` (`=0.12.0`, four small transitive crates) replaces the request parsing, keep-alive and chunked streaming that SSE needs; it is synchronous, so it keeps AGENTS.md's rule. Writing that by hand is about 200 lines of code we would own. The embedded assets use the `rust-embed` already in the tree (`skills.rs` is the pattern). Opening the browser is `open` on macOS and `xdg-open` on Linux through `std::process::Command`, no crate. The token is 16 bytes from `/dev/urandom`, hex, no crate; the page reads `?t=` once, keeps it in memory and sends it as a header. Shutdown is the existing Ctrl-C handler: the first Ctrl-C cancels every bot as `fx go` does, then the server stops.

**Driving.** The server is a driver like `fx go 1 2 3`: one std thread per running change, each holding the change's lock (`Project::lock`). The CLI keeps working beside it: a change `fx go` drives in another terminal shows as Running because `Project::driven` is true, and the server cannot act on it until that process exits, which the lock enforces. When a thread finishes at a stop, the server starts the next queued issue if a slot is free (Q3).

**Events.** The server tails `events.jsonl` by byte offset every few hundred milliseconds and forwards new records whose project matches. That covers S6, S5, Q1, A2 and A5 with no new event types. Issue-level changes made on GitHub (someone labels an issue there) have no event; the page refetches `/api/issues` on load, after each of its own writes, on window focus, and on a slow timer.

**Dev fixture.** The existing sandbox is the fixture: `FACTORY_HOME` pointing at a directory with a prepared `events.jsonl`, `FAKE_GH_STORE` and `examples/fake_gh` first on `PATH`. A `--fixture` flag would duplicate it. A `just ui-fixture` recipe that sets these up and runs `fx ui` is enough, and the server tests use the same sandbox.

## 4. Front-end build

**Existing web code:** none. No `package.json`, no HTML, no CSS anywhere outside the kickoff bundle.

**Toolchain** (as the bundle proposes, nothing found in the code argues against it): `ui/` with Vite, React, TypeScript, Tailwind v4 (the tokens file already carries the `@theme inline` block to uncomment), shadcn components copied in as source, `lucide-react`. Fonts bundled from `@fontsource/instrument-sans` and `@fontsource/jetbrains-mono` so the page loads nothing from the network. Markdown: `marked` with `dompurify`, because issue bodies are untrusted. The floor is a 2D canvas ported from the prototype. No state library.

**Embedding.** `#[derive(RustEmbed)] #[folder = "ui/dist/"]` in `src/ui.rs`, served with content types by extension and `index.html` for `/`. `rust-embed` needs the folder at compile time, so `cargo build` needs a built `ui/dist`. Two ways, see question 7.

**justfile.** New recipes: `ui-install` (`npm ci --prefix ui`), `ui` (`npm run build --prefix ui`), `ui-dev` (Vite with a proxy to `fx ui --port 7777 --no-open`), `design-check` (`node .claude/skills/design-language/scripts/check.mjs --changed`). `check` gains `just ui` and `just design-check --all`. `build` and `release` depend on `ui`.

## 5. Conventions

- **AGENTS.md** (CLAUDE.md only says to read it): Rust 2024, one binary, no async runtime outside ACP, no unneeded network calls; dependencies pinned `=x.y.z` and added only when they replace real code; agents only over ACP, GitHub only through `gh`, git only through `git`; OpenSpec for every change, archived with `openspec archive <name> -y` once merged; Conventional Commits with a scope; before committing, run `thermo-nuclear-code-quality-review`, `ponytail-review`, `no-comments` and `unslop` over the diff; smallest code, comments only for a why, a small test for every non-trivial branch, tests on the scripted agent and fake `gh`, errors say what to do next, output through `anstream`. Where the code and README or docs/concepts.md disagree, fix one in the same change.
- **OpenSpec** (`openspec/config.yaml`, schema `spec-driven`): a change is `openspec/changes/<name>/` with `proposal.md` (Why, What Changes, Capabilities new/modified, Impact), `design.md` when needed, `tasks.md` (numbered sections, checkboxes), and `specs/<capability>/spec.md` deltas with `### Requirement` / `#### Scenario` in SHALL form. `just check` runs `openspec validate --all --strict`. Existing capabilities: `bots`, `change`, `cli`, `evals`, `event-log`, `github`, `init`, `merge`, `settings`, `triage`. A `ui` capability is new; `cli` gets the `fx ui` command; `settings` gets any new key. Archived changes under `openspec/changes/archive/<date>-<name>/` show the house style (`2026-10-22-add-path-command` is a good small example).
- **Bundle conventions that the repo overrides:** the kickoff says to mention `just design-check` in `CLAUDE.md`; here that goes in AGENTS.md's Commands section. The openspec-plan's "CI hook" is `just check`. The plan's change 3 (`add-design-language-check`) is Phase 2 work, not an OpenSpec change: it adds no product behaviour.
- **`skills/`** is the product's bundled skill set: `skills.rs` embeds the whole folder into `fx` with `rust-embed` and hands each role its skills (`skills::bundled`); `skills/NOTICE.md` records their licences. Anything put there ships to every bot in every project. The design-language skill therefore goes in `.claude/skills/design-language/`, beside the `openspec-*` Claude Code skills already there. `skills::PROJECT_DIRS` also searches `.claude/skills`, so later `.factory/settings.jsonc` can give the builder role `design-language`, and bots building the UI would follow it.

## 6. Risks and conflicts

1. **Prompts are inside the stage methods.** `Steps::approve`, `checkpoint`, `ask` and `merge` label the issue, print, and call `out::choose` in one method; `merge::land` is private and only reachable from inside the `Merge?` loop. `out::choose` returns `None` when stdin is not a terminal, but `fx ui`'s stdin is one. The server needs the stop without the prompt. A flag in `out` makes `can_ask` false for the process, so every stop records its labels and returns `later` as it does without a terminal. `land` and the answer-recording halves of `ask`, `checkpoint` and `revise` become `pub(crate)` functions the API calls. A small refactor, but it touches the stop handling at the centre of `drive.rs`.
2. **Interrupts are process-wide.** `out::INTERRUPTS` and `acp::interrupt` stop every bot at once. Pausing one run (W5) needs a per-change cancel flag threaded through `bot::run` into `converse`. Not needed for v1 if pause is deferred.
3. **No queue order, no limit, no scheduler** (Q2, Q3, Q4). All three are new behaviour, not UI.
4. **Every GitHub read is a `gh` process** (`github` spec: no cache). `Gh::list` takes about a second; `Gh::label` calls `view` first, so a queue toggle is two `gh` calls. The page must not poll GitHub on a short timer. The event stream carries no GitHub changes.
5. **Every fold reads the whole log.** `Log::records` reads and parses `events.jsonl` in full; `drive` does it once per step. The server would do it per request and per SSE tick. Fine at today's size; docs/concepts.md already lists log growth as open.
6. **Diffs change with no event** while a builder works. The Changes tab polls (every few seconds while an attempt is open) or the server watches the worktree. Polling is simpler.
7. **Untrusted content.** Issue bodies and comments are Markdown from anyone with access to the repo; transcripts hold whatever a bot printed. Render through a sanitizer and never as raw HTML.
8. **The prototype's stages are not the CLI's.** Plan/Code/Test/Review becomes a lane set derived from `Next` (question 4). The glossary names "Planning, Coding, Testing, Review" as placeholders, so this is expected.
9. **"Approve" means two things.** The prototype's workspace has one approve-and-merge action; factory has Approve (the proposal, before any build cost) and Merge (after review). The workspace header needs both, each shown only at its stop, and the Spec tab is where approval happens.
10. **Glossary gaps.** "Has a question" and "Ready for review" do not cover `Approve` and `Checkpoint`; "Paused" has no equivalent, but a live change nobody drives ("stopped" in `fx issues`) needs a word and a Resume action. Question 5.
11. **Editing a triaged body** overwrites factory's issue format and the collapsed original. It is allowed by design (the verdict goes stale and `fx triage` rewrites), but the reader should not hide the marker and the `<details>` block from the editor.
12. **`settings.rs` rejects unknown keys**, so an agent limit setting is a code change in `Settings` and the `settings` spec, not just a file.
13. **The server coexists with CLI drivers** through the file lock. Correct, but a run driven elsewhere is read-only in the UI, and the UI should say so rather than fail on `decide`.

## 7. Open questions

Only what the code cannot settle. Each has a recommended answer.

1. **Queue order and reorder (Q4).** Labels hold no order. Options: a new log event (`Queued { position }`) folded into an order; a GitHub Project board; or issue-number order with no reorder. **Recommend:** issue-number order and no reorder in v1, and drop Q4's up/down. Revisit when the queue is long enough to need it.
2. **Agent limit (Q2).** No setting exists. **Recommend:** a new `limit` key (user layer, default 2) read by the server; the stepper changes the running value in memory only, since `fx settings` writes nothing and settings are edited in files. The CLI ignores it.
3. **Auto-start (Q3).** Starting a queued issue costs money (triage if needed, then shaping). **Recommend:** yes, the server starts the next queued issue when a slot frees, because queueing already means "shape this" in docs/concepts.md; the UI's Queue button is the person's consent.
4. **Lane names (A1).** From `Next`: **recommend** five lanes, Shape (`Shape`, `Approve`), Build (`Build`, `Step`, `Lead`, `Ask`), Check (`Checks`, `Verify`, `Checkpoint`), Review (`Review`), Merge (`Message`, `Merge`). The glossary rows for stage names change to these.
5. **Needs-you vocabulary (A7).** **Recommend** no new terms: "Has a question" covers `Approve`, `Checkpoint` and `Ask` (factory is asking you something, and the panel shows which: `Approve?`, `Go on?`, or the lead's question with its options), and "Ready for review" covers `Merge`. Add "Stopped" (a live change nobody drives) with a Resume action, and drop "Paused" until pause exists.
6. **Terminal (W5).** **Recommend** read-only in v1: the transcripts, newest last, following as they grow. No PTY, no pause. Interactive shell and pause each get their own later change if wanted.
7. **Embedding the front end.** `cargo build` needs `ui/dist`. Either commit `ui/dist` (Vite with fixed file names, three files, rebuilt by `just ui`, and `just check` fails if it is stale) or a `build.rs` that runs npm when the folder is missing, which makes node an install requirement for `cargo install` and `uv tool install`. **Recommend:** commit `ui/dist`, because both install paths build from source and today need only Rust.
8. **Markdown.** **Recommend** `marked` + `dompurify` in the page. The alternative, `gh api /markdown` for GitHub-rendered HTML, costs a network call per issue read.
9. **HTTP server.** **Recommend** `tiny_http =0.12.0` over a hand-rolled server. Say if you would rather own the 200 lines.
10. **GitHub refresh.** **Recommend** refetch `/api/issues` on load, after each write the page makes, on window focus, and every 60 seconds; no faster.
11. **`fx ui` flags.** **Recommend** only `--port <n>` (default: a free port) and `--no-open`. The URL with its token is always printed.
12. **Approve and Merge in the workspace (W6).** **Recommend** both, each shown only at its stop: Approve (with Revise and Drop) at `Approve?`; Merge (with Revise) at `Merge?`; Go on (with Revise) at the checkpoint; the question's options at `Ask`. Editing the commit message happens inline at `Merge?`.
13. **The design check in `just check`.** It needs node, which `openspec validate` already needs. **Recommend** yes, over the whole front end.

## Decisions (2026-10-22)

The answer to the questions above: **use libraries where possible, minimum code.** The recommended answers stand, with these adjustments:

- The server is `tiny_http`, the browser opens through the `open` crate, and the token comes from `getrandom`. Each is pinned and each replaces code we would otherwise own.
- Page: Vite, React, TypeScript, Tailwind v4, shadcn, `lucide-react`, `marked` + `dompurify` for Markdown, a diff-rendering library for the Changes tab, `xterm.js` only if the terminal becomes interactive.

- Queue order, agent limit and scheduler are built as recommended: issue-number order, a `limit` setting, the server starts the next queued issue when a slot frees.

## Decisions (2026-10-23)

- The Terminal tab is a real shell in the worktree: xterm.js 6.0.0 with the fit addon on the page, as meks uses, and `portable-pty` on the server, streamed over SSE with POSTs for input and resize. The transcripts and exec routes were removed.
- The Changes tab always follows the last written file. The Follow agent switch was removed.
