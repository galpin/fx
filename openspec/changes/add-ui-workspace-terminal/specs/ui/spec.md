## ADDED Requirements

### Requirement: The transcript route

`GET /api/runs/:n/transcript` SHALL return every transcript file under the issue's transcripts directory, ordered by attempt, each with its name and its text cut to the last 64 KiB.

#### Scenario: Two attempts
- **WHEN** #12 has transcripts `1-triage.log` and `2-shape.log`
- **THEN** the route lists them in that order with their text

### Requirement: The Terminal tab

The workspace's Terminal tab SHALL show the transcripts on the code surface, each under its name, scrolled to the end, and SHALL refetch on events and every few seconds while the run is driven. It SHALL take no input.

#### Scenario: A bot at work
- **WHEN** the builder writes to its transcript
- **THEN** the tab shows the new text within a few seconds
