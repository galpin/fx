## Why

A parent can be opened in the reader, and the explorer and its session API exist (#148), but nothing in `fx ui` talks to them. A person needs a chat with the explorer and a breakdown that changes as the explorer's actions apply.

## What Changes

- The parent's Explore button in the reader is enabled. It calls `POST /api/issues/{n}/explore` and opens an Explore workspace over the Issues view, built like the change workspace.
- The workspace polls `GET /api/issues/{n}/explore` every second while `busy` and every five seconds otherwise.
- Header: issue link and title, "Exploring", "explorer · {model} · ${usd}", **File and triage N issues** (disabled; wired in #150) and close.
- Tabs Chat, Outline, Terminal. Chat holds the messages with each explorer message's applied actions and refusals inline, the working dot and activity while busy, and a reply box. A Breakdown panel sits beside it. Outline shows the outcome and decided lines. Terminal is the project shell.
- Closing calls `DELETE`, after a dialog when drafts are unfiled.
- Ladle stories and fixtures for the chat and the breakdown panel.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the Explore button and the Explore workspace.

## Impact

- `ui/src/components/Explore.tsx` (workspace and header), `ExploreChat.tsx`, `Breakdown.tsx`; `Issues.tsx` (button); `App.tsx` (slot and open/close state); `ui/src/lib/explore.ts` (types, action lines).
- `ui/src/lib/fixtures.ts`, `ui/src/stories/Panels.stories.tsx`; tests for the action lines.
- No server change; `ui/dist` is rebuilt.

## Design references

`docs/design/README.md`: Tokens (`--working`, `--card`), Type, Layout reference (Workspace), Dialog. Reuses `PanelHeader`'s link styling, `Markdown`, `Terminal`.

## Fidelity

The ASCII layout in issue #149 is the only visual (the mockup artifact was not readable). Adapted: the header is its own small component, since `PanelHeader` takes a `Run`.

## Simplicity

Left out: File and triage behaviour and exploring again (#150), docs (#151), streaming (state is polled), editing the breakdown by hand.
