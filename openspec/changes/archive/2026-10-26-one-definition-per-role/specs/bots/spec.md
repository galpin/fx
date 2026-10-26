## MODIFIED Requirements

### Requirement: Bundled skills by role

Each role SHALL be given the bundled skills listed in its definition, plus any the project adds in `roles.<role>.skills`, as paths to read and follow. A project SHALL NOT remove a bundled skill. The verifier, the check finder (`init-checks`) and the verify-skill writer (`init-verify-skill`) SHALL each load only their own skills.

#### Scenario: A project adds a skill
- **WHEN** `roles.builder.skills` holds `our-conventions` and the repository has `.claude/skills/our-conventions/SKILL.md`
- **THEN** the builder's prompt lists that skill after the bundled ones

#### Scenario: The check finder loads no bundled skills
- **WHEN** `fx init` finds the project's checks
- **THEN** the prompt lists no bundled skills

## ADDED Requirements

### Requirement: One definition per role

Each role SHALL be defined by one compiled-in file, `roles/<name>.md`, whose front matter holds `role`, `tier`, `read_only`, `verify_skill` and `skills`, and whose body is the role's prompt. The tier, read-only flag, skills, verify-skill rule and prompt used to run a role SHALL come from that definition. The tier SHALL be `cheap`, `standard` or `strong`, or `proposer` for the builder, which runs on the tier the proposer picked. A definition with a missing key, an unknown key or an unknown tier SHALL fail the build's tests.

#### Scenario: A prompt names a skill
- **WHEN** a role's prompt names a bundled skill in backticks
- **THEN** that skill is in the role's `skills`

#### Scenario: The verify skill is added
- **WHEN** a role's `verify_skill` is true and the project sets `verify`
- **THEN** the role's skills list the project's verify skill after the bundled ones

#### Scenario: Old cost entries
- **WHEN** the costs file holds entries whose role is `verifier` from before the split
- **THEN** they are read and shown as before

### Requirement: The verifier is three roles

The verify step SHALL run as `verifier`. At `fx init`, finding the checks SHALL run as `init-checks`, read-only, and writing the verify skill SHALL run as `init-verify-skill`. Each SHALL be recorded in costs under its own role name.

#### Scenario: Init attempts are recorded by role
- **WHEN** `fx init` finds the checks
- **THEN** the attempt is recorded with role `init-checks`
