## ADDED Requirements

### Requirement: Show the roles

`fx roles` SHALL list every role in the order it runs, one line each, with its stage, tier, models and skills. The models SHALL be those of the role's effective tier from `tiers`, in the order tried. The init roles SHALL follow in their own section. `fx roles <name>` SHALL print that role's definition: its front matter, then its prompt. An unknown name SHALL be an error naming the valid roles and exit non-zero. It SHALL write nothing.

#### Scenario: List the roles
- **WHEN** a person runs `fx roles`
- **THEN** it prints triager, proposer, builder, verifier, reviewer, lead and scribe in that order, then a section with `init-checks` and `init-verify-skill`, each with stage, tier, models and skills

#### Scenario: One role
- **WHEN** a person runs `fx roles builder`
- **THEN** it prints the builder's front matter, then its prompt

#### Scenario: Unknown role
- **WHEN** a person runs `fx roles nobody`
- **THEN** it exits non-zero with an error naming the valid roles
