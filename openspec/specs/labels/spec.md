# labels Specification

## Purpose
TBD - created by archiving change unprefixed-labels. Update Purpose after archive.

## Requirements

### Requirement: Labels without a prefix

fx SHALL mark issues with the labels `needs info`, `parent`, `ready`, `queued`, `proposing`, `proposed`, `building`, `ready to merge`, `failed`, `merged`, `needs you` and `yolo`, with no `fx: ` prefix. It SHALL tell its stage labels from others by name: setting a stage SHALL remove any other stage label and leave the issue's other labels alone, and `fx:issues` SHALL show the issue's stage label as its stage.

#### Scenario: Setting a stage
- **WHEN** issue 12 is labelled `bug` and `ready`, and fx starts it
- **THEN** it is labelled `bug` and `building`

#### Scenario: Listing issues
- **WHEN** issue 12 is labelled `building` and `needs you`
- **THEN** `fx:issues` shows its stage as `building` and says it needs the person

### Requirement: init upgrades prefixed labels

`fx:init` SHALL, before creating missing labels, upgrade each `fx: <name>` label for each of fx's label names, matching names in any case. When the repository has no `<name>` label, it SHALL rename `fx: <name>` to `<name>`. When `<name>` exists, it SHALL add `<name>` to every issue and pull request, open or closed, labelled `fx: <name>`, then delete `fx: <name>`. Since fx compares its labels exactly, it SHALL rename a label that matches one of fx's names in a different case, such as the repository's own `Ready`, to fx's spelling. It SHALL say which labels it renamed and which it merged.

#### Scenario: Renaming
- **WHEN** the repository has `fx: building` on issue 12 and no `building` label
- **THEN** `fx:init` renames the label to `building`, and issue 12 is labelled `building`

#### Scenario: Adopting an existing label
- **WHEN** the repository has its own `ready` label, and `fx: ready` is on open issue 12, closed issue 13 and pull request 14
- **THEN** `fx:init` labels 12, 13 and 14 `ready` and deletes `fx: ready`

#### Scenario: Running again
- **WHEN** `fx:init` has upgraded the repository's labels
- **THEN** running it again renames, merges and creates nothing

#### Scenario: A label in a different case
- **WHEN** the repository has its own `Ready` label on issue 13
- **THEN** `fx:init` renames it to `ready`, and starting issue 13 replaces `ready` with `building`
