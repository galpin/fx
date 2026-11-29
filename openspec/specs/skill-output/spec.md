# skill-output Specification

## Purpose
How fx's skills show their results to the person: in Markdown, with tables for tabular output.

## Requirements

### Requirement: Skills respond in Markdown

Every fx skill SHALL tell the agent to respond to the person in Markdown, and to show output that is a table, such as `fx:issues`'s list of issues and `fx:check`'s skills, as a Markdown table rather than as plain text in a code block. The skills SHALL NOT prescribe an exact layout for each response.

#### Scenario: Listing issues
- **WHEN** the person runs `fx:issues`
- **THEN** the agent shows the issues as a Markdown table, followed by what needs the person

#### Scenario: Checking what fx needs
- **WHEN** the person runs `fx:check` or `fx:init`
- **THEN** the agent shows the skills as a Markdown table, with the verify skill and tools in Markdown

### Requirement: Pasteable commands stay in code blocks

When a skill gives the person a command to run themselves, such as `fx:go` or `fx:review` outside herdr, it SHALL give it exactly as printed, in a code block.

#### Scenario: Starting an agent outside herdr
- **WHEN** `fx:go` prints the command to start an agent
- **THEN** the agent gives the person that command unchanged, in a code block

### Requirement: Full issue titles

`fx issues` SHALL print each issue's full title, without cutting it short.

#### Scenario: A long title
- **WHEN** an open issue's title is longer than 40 characters
- **THEN** `fx issues` prints the whole title on that issue's row
