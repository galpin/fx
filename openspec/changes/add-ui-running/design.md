## Context

See proposal.md. `drive::go` takes a change from wherever it stands to its next stop and returns; `out::choose` and `out::ask` return `None` when nobody can be asked, and every stop then records its labels and returns `later`. `fx go 1 2 3` already drives several changes on std threads with one file lock per change. `fx ui`'s stdin is a terminal, so today its stops would prompt.

## Goals / Non-Goals

**Goals:** the server drives exactly as the CLI does, through the same functions, with one new switch; the page sees every change the log knows, whoever drives it.

**Non-Goals:** acting at a stop (next change), pausing a bot, a queue order, remembering a limit set from the page.

## Decisions

- **One switch in `out`**, `out::never_ask()`, set once by `fx ui`, makes `can_ask`, `choose` and `ask` behave as without a terminal. Nothing in `drive` changes. The alternative, threading a flag through `Ctx`, is more plumbing for the same effect.
- **`Ctx` behind an `Arc`.** `ui::serve` takes `Ctx` by value and shares it with request and drive threads, so threads are plain `std::thread::spawn` and outlive the accept loop until joined. At Ctrl-C the loop ends, the bots cancel through the existing interrupt, and the server joins its drive threads so each attempt is recorded as interrupted, as `fx go` does.
- **A `Driver`** (in `src/ui.rs`): the limit, the drive threads by issue, and the issues started this session. `fill` lists queued issues through `gh` and starts them while there is room; it runs at start, after a queue write, when a drive thread ends, and from the accept loop once a minute. Starting runs `drive::go(ctx, n, false, false)` under `out::with_issue(n, …)`, so the server's own output reads like `fx go 1 2 3`. An issue whose drive returned an error (say, `gh` was down before the change existed) is remembered and not retried every minute; one whose drive returned normally may start again if it is queued again.
- **Running counts threads, not locks.** A change driven by another process shows as driven through `Project::driven` but does not count against this server's limit, since that process's spend counts against its own limit, not this server's.
- **`/api/limit/:n` in the path**, not a JSON body, so no route needs a body yet.
- **`change::Next` to names** by one function in `change.rs`: the step, its lane and its stop. The lanes are Shape (`Shape`, `Approve`), Build (`Build`, `Step`, `Lead`, `Ask`), Check (`Checks`, `Verify`, `Checkpoint`), Review (`Review`), Merge (`Message`, `Merge`); `Failed` and `Gone` have no lane. The page gets names, never the enum.
- **Runs fold the log once per request** through `drive::current`, as `fx issues` does. The attempts and cost come from the same events and the ledger.
- **The page joins runs to issues by number** for titles and labels; `/api/runs` carries no GitHub data.

## Risks / Trade-offs

- [`fill` calls `gh issue list` once a minute and after each queue write] → one call a minute is the cost of a scheduler with no cache, as the `github` spec asks.
- [The server starts an issue the person queued in a terminal or on GitHub] → by design: queued means "work on this"; the limit bounds the spend.
- [A stop records labels and the drive thread ends; the lock frees] → the page acts through the log and drives again (next change); meanwhile `fx go` in a terminal can take the change, which the lock makes safe.
