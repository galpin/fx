## ADDED Requirements

### Requirement: Issues lists a failed change with fx go

`fx issues` SHALL show a failed change as `failed · fx go N`.

#### Scenario: A failed change
- **WHEN** #12's change has failed
- **THEN** its line says `failed · fx go 12`
