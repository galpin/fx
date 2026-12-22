## ADDED Requirements

### Requirement: fx check says whether fx's herdr layout is installed

When `herdr-app` is on PATH, `fx check` SHALL say whether fx's herdr layout and mod are installed in herdr's folder, and whether the installed mod matches this fx's, naming `fx:herdr` when they are missing or differ. It SHALL not fail on either.

#### Scenario: Not installed
- **WHEN** herdr-app is installed and herdr's folder has no `fx-stack` mod
- **THEN** `fx check` says the herdr layout is not installed and to run `fx:herdr`

#### Scenario: Older mod
- **WHEN** the installed `fx-stack` mod differs from the one this fx ships
- **THEN** `fx check` says to run `fx:herdr` to upgrade it
