## ADDED Requirements

### Requirement: The floor tells merge states apart

For a change at the merge stop that nothing drives, the floor SHALL show it under needs you as "Ready for review". For one at the merge stop that a process drives, a terminal waiting at **Merge?**, it SHALL show it under needs you as "waiting in a terminal". For a merging step that a process drives, it SHALL show it as working, "merging". A merging step that nothing drives SHALL show as "Stopped".

#### Scenario: Waiting for the person
- **WHEN** the change is at the merge stop and not driven
- **THEN** it needs you, reading "Ready for review"

#### Scenario: A terminal at Merge?
- **WHEN** the change is at the merge stop and driven
- **THEN** it needs you, reading "waiting in a terminal"

#### Scenario: Merging
- **WHEN** the step is merging and driven
- **THEN** it is working, reading "merging", and not under needs you

#### Scenario: An interrupted merge
- **WHEN** the step is merging and not driven
- **THEN** it reads "Stopped"
