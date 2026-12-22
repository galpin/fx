# issues-json Specification

## Purpose
`fx issues --json` gives programs, such as fx's herdr mod, the rows `fx issues` prints, so they don't work out an issue's next step themselves.

## Requirements

### Requirement: fx issues prints JSON on request

`fx issues --json` SHALL print a JSON array with one object per open issue, in the order `fx issues` prints them, with `number` (a number), `title`, `kind`, `stage`, `needs_you` (a boolean), `cost` and `next`, each string as `fx issues` shows it and empty when it shows nothing. It SHALL print nothing else on standard output. Without `jq` it SHALL fail and say to install it.

#### Scenario: Two open issues
- **WHEN** the repository has two open issues and the person runs `fx issues --json`
- **THEN** it prints an array of two objects whose `next` matches the NEXT column `fx issues` prints for each

#### Scenario: An issue that needs the person
- **WHEN** an open issue has the `needs you` label
- **THEN** its object has `"needs_you": true`
