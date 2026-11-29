## Why

fx's agents get an issue as text, so a screenshot reaches them only as its link. In a private repository that link returns 404 without auth, and triage's instructions tell it to say it can't read the attachment, so it gives up on images it could read. `gh api <link> > <file>` returns the file with the `gh` token, which every fx agent already has.

## What Changes

- Triage, the change agent and the reviewer each download the issue's attachments with `gh api <link> > <file>` into a temporary folder and open them.
- Triage says it can't read an attachment only when the download fails or the file can't be opened.
- A triage eval checks that triage tries the download and, when it fails, says so without guessing what the screenshot shows.

Claude Code asks before each download: it never pre-approves a command that writes a file with `>`, whatever the skill's `allowed-tools` says.

The download is a sentence in each agent's instructions rather than a step in `fx.sh`. A script step would also need to find links in the text, pick a folder and tell the agent where the files are; the agents already find links in the issue and choose which to open.

## Capabilities

### New Capabilities

- `issue-attachments`: how fx's agents see the files attached to an issue.

## Impact

- `plugin/skills/triage/references/triage-issue.md`.
- `plugin/skills/go/references/change.md`, `plugin/skills/review/references/reviewing.md`.
- `plugin/evals/triage-screenshot/`, `AGENTS.md`, `tests/evals.sh`, `CHANGELOG.md`. No change to `fx.sh` or its tests.
