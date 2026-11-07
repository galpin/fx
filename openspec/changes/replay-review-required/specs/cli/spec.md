## ADDED Requirements

### Requirement: Replay the review-required skill

`fx gate replay` SHALL replay the review-required skill over the current project's covered changes, as the review-gate spec describes, and print how many agent calls it will make before the first. It SHALL print each disagreement with the change's issue, its score, the replayed `spec` and `human`, the reasons and each attempt's reading, and mark false safes. After them it SHALL print, for each false safe, a Markdown table row for the skill's worked examples: the issue's title and the `human` or `spec` value the change needed. It SHALL write no file, exit `0`, and piped output SHALL hold no escape codes. When no change is covered it SHALL say so and call no agent. It SHALL NOT run from `just check`.

#### Scenario: A false safe
- **WHEN** one covered change is a false safe
- **THEN** the output marks it and ends with a row such as `| Add a flag to fx go | full |`

#### Scenario: Nothing covered
- **WHEN** every scored change lacks a `head`
- **THEN** the command says none can be replayed, calls no agent and exits `0`

#### Scenario: Agreement
- **WHEN** every verdict agrees with its outcome
- **THEN** the output says no disagreements and prints no example rows
