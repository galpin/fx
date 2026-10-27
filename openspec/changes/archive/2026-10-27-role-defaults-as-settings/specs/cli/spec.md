## MODIFIED Requirements

### Requirement: Show the roles

`fx roles` SHALL list every role in the order it runs, one line each, with its stage, tier, models and skills, as merged from settings. The models SHALL be those of the role's effective tier from `tiers`, in the order tried. The init roles SHALL follow in their own section, and a last line SHALL show the limits. `fx roles <name>` SHALL print that role's definition: its front matter with the effective tier and skills, then its prompt. An unknown name SHALL be an error naming the valid roles and exit non-zero. It SHALL write nothing.

#### Scenario: List the roles
- **WHEN** a person runs `fx roles`
- **THEN** it prints triager, proposer, builder, verifier, reviewer, lead and scribe in that order, then a section with `init-checks` and `init-verify-skill`, each with stage, tier, models and skills, then a line with the limits

#### Scenario: One role
- **WHEN** a person runs `fx roles builder`
- **THEN** it prints the builder's front matter, then its prompt

#### Scenario: A project replaces skills
- **WHEN** the project sets `roles.builder.skills` to `["tdd"]` and runs `fx roles builder`
- **THEN** the front matter lists `tdd` alone

#### Scenario: Unknown role
- **WHEN** a person runs `fx roles nobody`
- **THEN** it exits non-zero with an error naming the valid roles
