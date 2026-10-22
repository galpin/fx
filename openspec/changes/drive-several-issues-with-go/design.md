## Context

`drive::go(ctx, number, skip_approval, yolo)` drives one change and blocks. Output goes through `out` helpers that know nothing of the issue. Ctrl-C is already process-wide (`INTERRUPTS`), and every bot loop polls `out::interrupted()`. Each ACP call builds its own current-thread tokio runtime, and the per-change file lock already allows several drivers in one process.

## Decisions

**One OS thread per issue, `std::thread::scope`.** `Ctx` is borrowed by every thread, so it must be `Sync`; if a field is not, fix that field rather than clone the context. No async runtime is added.

**Label in a thread-local in `out`.** `out::with_issue(n, f)` sets it for the thread. Every helper (`step`, `detail`, `done`, `waiting`, `failed`, `heading`) prefixes each line of its text with `#N ` when a label is set. No call sites in `drive.rs` change. A single issue sets no label, so its output is untouched. Rejected: passing an issue argument through every helper, which touches hundreds of calls.

**Prompts under one `Mutex` in `out`.** `choose` and `ask` hold it from printing the question to reading the answer, and prefix the question with the label (`#2 Go on?`). Other threads keep running and print their lines meanwhile; those lines may appear between a question and its answer's echo, which is accepted ("keep it simple"). Prompts queue in arrival order. `choose` with no terminal still returns `None`, so each change stops where it needs the person and prints what it waits for.

**Interrupts need no new mechanism.** The first Ctrl-C makes every thread's bot stop and record `Interrupted`; each `drive` bails `interrupted`. The second press exits `130` as today. A thread blocked reading stdin at a prompt cannot be woken, so the first Ctrl-C there takes effect once the person answers or the second press arrives; this matches today's single-issue behaviour.

**Result folding in `main.rs`.** `go_all` joins every thread, prints `#N: error` for each failure through `out::failed`, and returns `Err` when any failed or when interrupted, so the existing `main` mapping gives `130` or `1`. With one issue it calls `drive::go` directly and returns its result unchanged.

**Flags.** `--skip-approval` and `--yolo` apply to every listed issue.

## Risks

- A panic in one thread must not take down the others: join results and turn a panic into that issue's failure.
- `Ctx` or something it holds may not be `Sync`; found at compile time.
