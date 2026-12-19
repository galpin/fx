## MODIFIED Requirements

### Requirement: The openspec folder decides

When the person chooses no mode, fx SHALL use the OpenSpec workflow in a repository that has an `openspec` folder at its root, and SHALL work on its issues without OpenSpec in one that doesn't. OpenSpec mode, chosen with `--openspec` or `fx.mode openspec`, SHALL need the folder.

#### Scenario: Repository with an openspec folder
- **WHEN** the person chooses no mode, the repository has an `openspec` folder and triage says `spec: yes`
- **THEN** the change agent writes an OpenSpec proposal and waits for the person's approval before building

#### Scenario: Repository without an openspec folder
- **WHEN** the person chooses no mode and the repository has no `openspec` folder
- **THEN** the change agent writes no proposal, asks for no approval, and builds from the issue, as for `spec: no`

#### Scenario: OpenSpec chosen without the folder
- **WHEN** the repository has no `openspec` folder and the person runs `fx:go 43 --openspec`, or `fx.mode` is `openspec`
- **THEN** `fx:go` fails, starts nothing, and says to set OpenSpec up with `openspec init`
