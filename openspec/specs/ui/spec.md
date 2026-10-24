# ui Specification

## Purpose
TBD - created by archiving change highlight-changes-diff. Update Purpose after archive.

## Requirements

### Requirement: Syntax colour in the Changes tab

The Changes tab SHALL colour the code of each hunk line by the language of the file, chosen from its extension, using the theme tokens so it reads in the light and dark themes. Added, deleted and unchanged lines SHALL keep their tints, line numbers and signs. A file whose language is not recognised SHALL show as plain text. The diff SHALL still refetch on events and, while an attempt is open, every few seconds.

#### Scenario: A recognised file
- **WHEN** the person picks `src/cost.rs`
- **THEN** its keywords, strings and comments are coloured, and added lines keep the add tint

#### Scenario: An unrecognised file
- **WHEN** the person picks a file with an extension the tab has no language for
- **THEN** its code shows as plain text

#### Scenario: A comment spanning lines in a hunk
- **WHEN** a hunk holds a block comment over several lines
- **THEN** every line of the comment is coloured as a comment
