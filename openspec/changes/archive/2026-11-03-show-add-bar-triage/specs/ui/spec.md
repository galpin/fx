## ADDED Requirements

### Requirement: The command bar's triage shows in the reader

While a triage started from the command bar runs, the reader of that issue SHALL show "Triaging…" in place of Queue and Triage, as when Triage is pressed in the reader, and the `q` shortcut SHALL NOT queue it. The mark SHALL clear when the triage ends, whether it succeeds or fails.

#### Scenario: Reader opened during the bar's triage
- **WHEN** an idea is added from the command bar and its issue is opened in the Issues view before triage ends
- **THEN** the reader shows "Triaging…" and no Queue or Triage until triage ends
