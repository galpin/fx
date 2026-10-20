## Context

The prototype in `galpin/mekanoids` (`mek/`) already has working settings, an event store, a `gh` wrapper, and a scripted agent and fake `gh` for tests. This change ports what fits and drops the rest: the `gh` cache, the per-project log, and the UI.

## Decisions

- **One log for every project.** Each event carries `project` (`owner/name`) and `issue`, so a project's state is a fold of the lines that name it. `FACTORY_HOME` moves `~/.factory` for tests.
- **Appends under `File::lock`,** the standard library's advisory lock, held only for the write, one line per event. Reads take a shared lock and ignore a last line without its newline, which a crash cut short.
- **The ledger is written with the event.** `Log::end_attempt` appends an attempt's end to the log and its flat line to `costs.jsonl` together, so no caller writes one without the other. The ledger can be rebuilt from the log.
- **The change lock is an OS file lock** on `locks/<issue>.lock`, held for the whole command. The OS releases it when the process dies, so there is no stale lock to clear. The file holds the process id, for the refusal message.
- **Ctrl-C** sets a flag through `ctrlc`. The running bot sees it and cancels its session; a second Ctrl-C exits at once with 130.
- **No cache for `gh`.** Every read is a fresh `gh` call.
- **Labels are written with one `gh issue edit` call** that removes every other `fx:` stage label and adds the new one.
- **Output** goes through `anstream::println!`, which strips styles when stdout isn't a terminal or `NO_COLOR` is set. Five styles: bold for headings, dim for detail, green for done, yellow for waiting on you, red for failure.

## Risks / Trade-offs

- One log for every project is read whole by every command. Fine for an MVP; snapshots wait for the open question on log growth.
- Advisory locks do not guard against a process that ignores them; every writer is `fx`.
- **Distributed as a uv tool.** `pyproject.toml` builds `fx` into a Python wheel with maturin (`bindings = "bin"`), so `uv tool install git+https://github.com/galpin/factory` installs it. `cargo install` works too.
