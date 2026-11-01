## ADDED Requirements

### Requirement: The terminal fits its window

The `Terminal` component, in the Workspace's Terminal tab and in the Terminal modal, SHALL size its rows to the space below its header, so that the last row stays inside the visible window while output scrolls and no row is clipped. The page SHALL be as tall as the visible window, not the browser's largest viewport.

#### Scenario: Output that scrolls in the Workspace
- **WHEN** a Workspace's Terminal tab shows a shell that has printed more rows than fit
- **THEN** the last row, with the prompt, is fully visible above the window edge and the shell's row count matches the rows shown
