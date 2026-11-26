# Changelog

Notable changes to fx, newest first. The layout follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## Unreleased

### Added

- fx is a plugin for Claude Code and Codex, installed from this repository's marketplace, with a skill per action: `fx:init`, `fx:check`, `fx:new`, `fx:triage`, `fx:go`, `fx:issues`, `fx:open`, `fx:review`, `fx:merge`, `fx:drop` and `fx:close`.
- `fx:go` starts each issue in its own worktree with an agent that proposes, builds and tidies the change, then asks for an independent review with `fx:review`. Inside herdr each agent gets its own tab; elsewhere fx prints the command to start it, for PowerShell on Windows and bash elsewhere.
- `fx:review` has a fresh agent review the change in a fixed order: checks, OpenSpec, ponytail-review, comments, prose, the app, and how much human review it needs. `fx:merge` merges only after a clean review of the pull request's current commit.

### Removed

- The `fx` command, its web UI (`fx ui`), its bundled skills and roles, and its evals. The last version with them is in the history before this entry.
