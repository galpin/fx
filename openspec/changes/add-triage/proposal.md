## Why

Triage is the first thing factory does with an issue, and the first place a bot runs. It needs the ACP client, a way to read a bot's report, the bundled skills, and the issue format.

## What Changes

- An ACP client, ported from the prototype, that runs one session on the first model of a tier whose agent starts.
- Bot reports: every bot ends its reply with one fenced JSON block; a reply without a valid one is sent back once.
- Bundled skills, embedded in the binary and written to `~/.factory/skills/<version>/` on first use, given to each bot by role. A project adds skills through `roles.<role>.skills`.
- A draft brief for each role, in `briefs/`, embedded in the binary.
- factory's own `triage-issue` skill, with the issue format.
- `fx triage <n>`: the triager's verdict, the body rewritten into the issue format with the original kept, labels, the verdict comment, and an offer to shape a ready issue.

## Capabilities

### New Capabilities
- `bots`: how factory runs a bot: ACP, tiers, roles, skills, briefs, reports, transcripts and costs.
- `triage`: `fx triage` and the issue format.

### Modified Capabilities

None.

## Impact

Adds `agent-client-protocol` and `tokio` (current-thread runtime, inside the ACP client only), and `rust-embed` for skills and briefs.
