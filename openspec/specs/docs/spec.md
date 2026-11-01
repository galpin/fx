# docs Specification

## Purpose
TBD - created by archiving change document-explore-and-parents. Update Purpose after archive.

## Requirements

### Requirement: The docs describe Explore and parents

`docs/concepts.md` SHALL cover Explore, the explorer, parents, sub-issues, Next and Later, File and triage and a parent's worked-out status, with the explorer's actions and their item-state rules, and SHALL say that fx never triages, queues, proposes or drives a parent. `docs/design/README.md` SHALL have glossary entries for Explore, explorer, parent, sub-issue, "part of #N", "explore this", File and triage, Next and Later, and its layout reference SHALL cover a parent in the backlog and reader and the Explore workspace. Neither doc SHALL describe splitting an issue, the `fx: split` label or a split verdict.

#### Scenario: Looking up a term
- **WHEN** a person looks for "File and triage" in `docs/design/README.md`
- **THEN** the glossary defines it

#### Scenario: Searching for split
- **WHEN** `grep -rn -i split docs/ --include=*.md` runs
- **THEN** it finds nothing about splitting issues
