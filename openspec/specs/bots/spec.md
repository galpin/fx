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

Each role SHALL be given the skills in its effective `roles.<role>.skills`, which start as the bundled skills in its definition and which a project replaces as a whole, plus the project's `verify` skill for roles whose definition sets `verify_skill`, as paths to read and follow. A skill name SHALL be looked up in the project's skill folders first, then the bundled skills, so a project's skill replaces a bundled one of the same name. An unknown name SHALL be an error naming where factory looked. The verifier, the check finder (`init-checks`) and the verify-skill writer (`init-verify-skill`) SHALL each load only their own skills.

#### Scenario: A project adds a skill
- **WHEN** `roles.builder.skills` holds `our-conventions` and the repository has `.claude/skills/our-conventions/SKILL.md`
- **THEN** the builder's prompt lists that skill and no bundled one

#### Scenario: A project skill shadows a bundled one
- **WHEN** the repository has `.claude/skills/tdd/SKILL.md` and the builder's skills include `tdd`
- **THEN** the builder's prompt lists the repository's `tdd`

#### Scenario: An unknown skill
- **WHEN** a role lists a skill found in no skill folder and not bundled
- **THEN** factory fails naming the folders and the bundled skills it looked in

#### Scenario: The check finder loads no bundled skills
- **WHEN** `fx init` finds the project's checks
- **THEN** the prompt lists no bundled skills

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

### Requirement: One definition per role

Each role SHALL be defined by one compiled-in file, `roles/<name>.md`, whose front matter holds `role`, `tier`, `read_only`, `verify_skill` and `skills`, and whose body is the role's prompt. The file's `tier` and `skills` SHALL be the factory layer of `roles.<role>` in settings; the read-only flag, verify-skill rule and prompt SHALL come from the file alone. The tier SHALL be `cheap`, `standard` or `strong`, or `proposer` for the builder, which runs on the tier the proposer picked. A definition with a missing key, an unknown key or an unknown tier SHALL fail the build's tests.

#### Scenario: A prompt names a skill
- **WHEN** a role's prompt names a bundled skill in backticks and its effective skills omit it
- **THEN** settings fail to load

#### Scenario: The verify skill is added
- **WHEN** a role's `verify_skill` is true and the project sets `verify`
- **THEN** the role's skills list the project's verify skill after its `skills`

#### Scenario: Old cost entries
- **WHEN** the costs file holds entries whose role is `verifier` from before the split
- **THEN** they are read and shown as before

### Requirement: The verifier is three roles

The verify step SHALL run as `verifier`. At `fx init`, finding the checks SHALL run as `init-checks`, read-only, and writing the verify skill SHALL run as `init-verify-skill`. Each SHALL be recorded in costs under its own role name.

#### Scenario: Init attempts are recorded by role
- **WHEN** `fx init` finds the checks
- **THEN** the attempt is recorded with role `init-checks`

### Requirement: The explorer

The `explorer` role SHALL be read-only, run at the standard tier, and have the skills `openspec-explore`, `blast-radius`, `principle-sequence-verifiable-units` and `triage-issue`. Its prompt SHALL give it the parent's title and body, the filed sub-issues with their states, the Later lines and the current drafts, and tell it to read the code and talk the issue through, to change the breakdown only through actions, to keep each sub-issue to one change ordered so each can be verified alone, and not to write OpenSpec changes or files. Its replies SHALL end with actions, not a report, and a reply without valid actions SHALL NOT be retried or end the attempt.

#### Scenario: Listed
- **WHEN** `fx roles` runs
- **THEN** it lists the explorer with its skills

#### Scenario: No report
- **WHEN** an explorer reply has no json block
- **THEN** the session continues and the next prompt names the problem

### Requirement: Reports reject unknown fields

A bot's report SHALL be rejected, at any depth, when it holds a field its type does not have, even for types the log also stores and reads leniently. The message SHALL name the field as before.

#### Scenario: A verdict with a stray field
- **WHEN** the triager's report holds a field `Verdict` does not have
- **THEN** the report is not accepted and the bot is asked to reply again

#### Scenario: A stray field in a nested finding or resolution
- **WHEN** a reviewer's finding, or a builder's resolution, holds an unknown field
- **THEN** the report is not accepted

### Requirement: Issue images are given to bots as files

When factory gives a bot an issue, it SHALL download each image linked from the body or a comment, using the person's `gh` login, into a directory outside the repository, and SHALL replace the link in the text the bot gets with the local path. It SHALL NOT change the issue on GitHub. When an image cannot be downloaded, factory SHALL keep the link and add a note that it could not be read, and SHALL NOT fail the run.

#### Scenario: A screenshot in the body
- **WHEN** the triager is given an issue whose body links `https://github.com/user-attachments/assets/abc`
- **THEN** the prompt holds the path of the downloaded file in place of the link, and the issue body on GitHub is unchanged

#### Scenario: An image that cannot be fetched
- **WHEN** the download of a linked image fails
- **THEN** the prompt keeps the link and says the image could not be read, and the run goes on

#### Scenario: Every role
- **WHEN** the explorer, proposer, builder, reviewer or verifier is given an issue with an image
- **THEN** it gets the local path as the triager does

### Requirement: The reviewer judges spec and human

The reviewer's report SHALL carry `spec`, `human` and a reason for each, judged against the diff. A report without them SHALL be rejected as invalid. The reviewer MAY raise `human` above the triager's, and a lower value SHALL be ignored.

#### Scenario: A report without a decision
- **WHEN** the reviewer's report has a summary and findings only
- **THEN** the report is not accepted and the bot is asked to reply again
