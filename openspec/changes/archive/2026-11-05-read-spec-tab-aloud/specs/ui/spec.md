## ADDED Requirements

### Requirement: The Spec tab reads the open document aloud
The Spec tab SHALL offer Read, Pause/Resume and Stop controls and a Speed control for the open document, using the browser's speech. The Speed control SHALL set how fast the document is read, and changing it while reading SHALL continue from the word being spoken at the new speed. While reading, the Spec tab SHALL highlight the word being spoken in the rendered document, moving it with the speech, in both the light and dark themes. The highlight SHALL be removed when reading stops or finishes. Reading SHALL stop when another document is picked, when the open document's text changes, and when the Spec tab is left. When the browser cannot speak, the controls SHALL be disabled.

#### Scenario: Reading a document
- **WHEN** the person chooses Read on proposal.md
- **THEN** the document is spoken and the word being spoken is highlighted

#### Scenario: Pausing and stopping
- **WHEN** the person chooses Pause, then Resume, then Stop
- **THEN** speech pauses, continues, and ends, and the highlight is removed on Stop

#### Scenario: Changing the speed
- **WHEN** the person chooses 1.5× while a document is being read
- **THEN** the reading continues from the current word at 1.5×

#### Scenario: Picking another document
- **WHEN** the person picks design.md while proposal.md is being read
- **THEN** the reading stops and no word is highlighted

#### Scenario: Leaving the tab
- **WHEN** the person moves to another tab while a document is being read
- **THEN** the reading stops

#### Scenario: The browser cannot speak
- **WHEN** the browser has no speech synthesis
- **THEN** the controls, including Speed, are disabled and nothing fails
