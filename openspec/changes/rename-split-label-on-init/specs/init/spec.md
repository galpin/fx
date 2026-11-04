## MODIFIED Requirements

### Requirement: Factory's needs are set up, each after asking

`fx init` SHALL ask before it runs `openspec init` when the repository has no `openspec/` directory, and before it creates factory's labels on GitHub: every `fx:` stage label, `fx: needs you`, and the kind labels. Labels SHALL be compared ignoring case, and a label that exists SHALL NOT be created again or recoloured. When the repository has `fx: shaping` and no `fx: proposing`, or `fx: split` and no `fx: parent`, init SHALL rename the old label to the new one with `gh label edit`, under the same confirmation, instead of creating a second label, so issues that carry it keep their stage. When both exist, init SHALL leave both alone. A refusal SHALL stop init with the reason, what was skipped and how to do it by hand.

#### Scenario: OpenSpec turned down
- **WHEN** the person declines OpenSpec
- **THEN** init stops, says factory needs it and to run `openspec init`, and writes nothing to the repository

#### Scenario: A label differs in case
- **WHEN** the repository has a label `Bug`
- **THEN** init does not create `bug` and the label keeps its colour

#### Scenario: An old stage label
- **WHEN** the repository has `fx: shaping`, an issue carries it, and the person agrees
- **THEN** the repository has `fx: proposing` and not `fx: shaping`, and the issue carries `fx: proposing`

#### Scenario: Both stage labels
- **WHEN** the repository has both `fx: shaping` and `fx: proposing`
- **THEN** init renames and creates neither

#### Scenario: The old split label
- **WHEN** the repository has `fx: split` and no `fx: parent`, an issue carries `fx: split`, and the person agrees
- **THEN** the repository has `fx: parent` and not `fx: split`, and the issue carries `fx: parent`

#### Scenario: Both split and parent labels
- **WHEN** the repository has both `fx: split` and `fx: parent`
- **THEN** init renames and creates neither
