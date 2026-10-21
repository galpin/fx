## ADDED Requirements

### Requirement: A revision after approval is checked again

A revision made after approval SHALL clear the change's review and its commit message, so the change is verified, reviewed and given a fresh message before it is ready to merge.

#### Scenario: Revised at the merge stop
- **WHEN** the person revises a reviewed change that has a commit message
- **THEN** the next steps are a builder step, then verify, review and message, and only then merge
