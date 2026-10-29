# changelog Specification

## Purpose
TBD - created by archiving change add-changelog. Update Purpose after archive.

## Requirements

### Requirement: Changelog

The repo SHALL keep `CHANGELOG.md` at its root in the Keep a Changelog layout, with an `Unreleased` section holding Added, Changed, Fixed and Removed headings.

#### Scenario: Reading the changelog
- **WHEN** a person opens `CHANGELOG.md`
- **THEN** they find an `Unreleased` section with those four headings

### Requirement: Entry with every change

`AGENTS.md` SHALL tell contributors and bots to add an entry to `Unreleased` in the same change that is merged. The entry SHALL be one line, written for people who use `fx`, and name the issue number. User-visible `feat`, `fix`, `perf` and breaking changes SHALL need an entry. `docs`, `test`, `refactor` and `chore` changes SHALL need none unless they alter behaviour.

#### Scenario: A user-visible feature
- **WHEN** a `feat` change for #42 adds a command
- **THEN** its diff adds one line naming #42 under Added in `Unreleased`

#### Scenario: A refactor
- **WHEN** a `refactor` change leaves behaviour alone
- **THEN** it adds no entry
