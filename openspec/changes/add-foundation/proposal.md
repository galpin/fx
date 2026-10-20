## Why

Every `fx` command needs the same base: settings, the event log and cost ledger, GitHub through `gh`, git, a lock per change, and plain coloured output with prompts. Building these once, first, keeps each later command small.

## What Changes

- A `fx` binary with the eight commands of the README, each a stub until its own change lands, except `fx settings` and `fx issues`, which work here.
- Layered settings: factory's defaults, `.factory/settings.jsonc`, `~/.factory/settings.jsonc`, `~/.factory/<owner>__<name>/settings.jsonc`.
- One append-only event log, `~/.factory/events.jsonl`, and one cost ledger, `~/.factory/costs.jsonl`, shared by every project and written under a file lock.
- The data layout under `~/.factory/<owner>__<name>/`: `worktrees/<issue>`, `transcripts/<issue>/`, `locks/<issue>.lock`.
- GitHub through `gh` with no cache: read issues, write bodies, comments, labels and assignees.
- Output through `anstream` and `anstyle`: colour for status only, none when piped or with `NO_COLOR`. Prompts read one line from the terminal.
- A fake `gh` and a scripted ACP agent, as Cargo examples, for the tests of this and later changes.
- Packaging for `uv tool install`, through maturin.

## Capabilities

### New Capabilities
- `cli`: what every command shares: the repository it runs in, issue numbers, prompts, output, exit codes, interrupts and the lock.
- `settings`: the settings files, their layering and their keys.
- `event-log`: the event log and the cost ledger.
- `github`: how factory reads and writes issues and labels.

### Modified Capabilities

None.

## Impact

New crate. Dependencies: `clap`, `anyhow`, `serde`, `serde_json`, `jsonc-parser`, `anstream`, `anstyle`, `ctrlc`. `agent-client-protocol`, `tokio` and `rust-embed` arrive with triage.
