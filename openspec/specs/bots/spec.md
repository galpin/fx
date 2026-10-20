# bots Specification

## Purpose
TBD - created by archiving change add-triage. Update Purpose after archive.

## Requirements

### Requirement: Bots run over ACP

Every bot SHALL be one ACP session on a configured agent, started in the directory the bot works in. factory SHALL grant the agent's permission requests.

#### Scenario: A bot runs
- **WHEN** factory runs the triager
- **THEN** it starts the agent named by the triager's tier, over ACP, in the repository root

### Requirement: Tiers

A role SHALL run on a tier: `cheap`, `standard` or `strong`. factory SHALL take the first model in the tier whose agent starts and offers that model, and SHALL try the next when one does not.

#### Scenario: The first model is unavailable
- **WHEN** the first model of `standard` is not offered by its agent
- **THEN** factory runs the bot on the next model of `standard`

### Requirement: Reports

Every bot SHALL end its reply with one fenced JSON block, its report. factory SHALL act only on the report. A reply without a valid report SHALL be sent back once with the error; a second failure SHALL end the attempt as stuck.

#### Scenario: A malformed report
- **WHEN** a bot's report is missing a required field
- **THEN** factory sends the error back once and reads the corrected report

### Requirement: Bundled skills by role

Each role SHALL be given the bundled skills of its role, plus any the project adds in `roles.<role>.skills`, as paths to read and follow. A project SHALL NOT remove a bundled skill.

#### Scenario: A project adds a skill
- **WHEN** `roles.builder.skills` holds `our-conventions` and the repository has `.claude/skills/our-conventions/SKILL.md`
- **THEN** the builder's brief lists that skill after the bundled ones

### Requirement: Attempts are recorded

Each bot run SHALL record an `AttemptStarted` and an `AttemptEnded` event, with its outcome, summary, model, cost and duration, and SHALL append its cost to the ledger. Its transcript SHALL be kept under the project's `transcripts/<issue>/`.

#### Scenario: An attempt ends
- **WHEN** the triager finishes
- **THEN** the log holds its attempt with cost, and the ledger holds its line

### Requirement: Transcript path is shown at start

When a bot run starts, fx SHALL print the path of the transcript that run writes to, dimmed and alone on one line, directly after the step line.

#### Scenario: A bot starts
- **WHEN** fx starts a bot and has printed its step line
- **THEN** the next line is the dimmed path of that bot's transcript file
