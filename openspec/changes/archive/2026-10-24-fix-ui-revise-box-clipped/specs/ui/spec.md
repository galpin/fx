## ADDED Requirements

### Requirement: The agent panel is never clipped

While the agent panel is collapsed over the Agents view, everything in it SHALL stay visible whenever its content changes size, whether or not the page has refreshed its data. A control that opens inside the panel, such as the Revise notes box with its Cancel and Send notes buttons, SHALL show whole once it opens.

#### Scenario: Opening the Revise notes box

- **WHEN** a run waits at `Approve?` or `Merge?` and the user clicks Revise
- **THEN** the notes box and its Cancel and Send notes buttons are fully visible, or reachable by scrolling the panel when the stage is shorter than the panel

#### Scenario: Resizing the window with the panel open

- **WHEN** the panel is open and the window becomes taller or shorter
- **THEN** the panel is not cut off at its earlier size

#### Scenario: Expanding after the panel grew

- **WHEN** the user opens the Revise notes box and then expands the panel to the workspace
- **THEN** the panel still grows into the workspace with the existing transition
