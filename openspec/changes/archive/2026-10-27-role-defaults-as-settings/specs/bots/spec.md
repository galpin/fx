## MODIFIED Requirements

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
