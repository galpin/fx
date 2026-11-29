# openspec-optional Specification

## Purpose
TBD - created by archiving change optional-openspec. Update Purpose after archive.

## Requirements

### Requirement: The openspec folder decides

fx SHALL use the OpenSpec workflow in a repository that has an `openspec` folder at its root, and SHALL work on its issues without OpenSpec in one that doesn't.

#### Scenario: Repository with an openspec folder
- **WHEN** the repository has an `openspec` folder and triage says `spec: yes`
- **THEN** the change agent writes an OpenSpec proposal and waits for the person's approval before building

#### Scenario: Repository without an openspec folder
- **WHEN** the repository has no `openspec` folder
- **THEN** the change agent writes no proposal, asks for no approval, and builds from the issue, as for `spec: no`

### Requirement: spec is n/a without OpenSpec

In a repository with no `openspec` folder, triage and review SHALL write `spec: n/a` with a reason, and still decide `human`. The change agent SHALL read `spec: n/a` as it reads `spec: no`.

#### Scenario: Triage without OpenSpec
- **WHEN** triage marks an issue ready in a repository with no `openspec` folder
- **THEN** its comment has `spec: n/a (<reason>)` and a `human:` line
