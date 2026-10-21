## Why

A person working an issue with fx often wants to read it on GitHub. Today they have to find the URL themselves. `gh issue view <n> --web` already opens the browser on every platform, so fx can offer it with no new dependency and no per-OS code.

## What Changes

- Add `fx open <issue>`, which runs `gh issue view <issue> --web --repo <repo>` for the project's repository.
- `fx --help` lists `open` as "Open the issue on GitHub in your browser".
- The README command list gains `fx open 12`, with a short `### fx open` section it links to.

Out of scope: opening the change's pull request, and working out the issue from the current branch.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli`: a new `fx open` command.

## Impact

- `src/gh.rs`: `Gh::browse(number)`, through the existing `issue()` helper.
- `src/main.rs`: an `Open { issue: u64 }` subcommand and its match arm.
- `README.md`: command table row and section.
- No new dependency.
