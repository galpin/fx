## ADDED Requirements

### Requirement: fx split

`fx split <n>` SHALL file the sub-issues of #n's latest split, from the triager's `split` verdict or the proposer's split, whichever the log holds last. Each sub-issue SHALL be created with the `covers` text and a line `Split from #n` as its body, then linked as a GitHub sub-issue of #n. When the link fails, the issue SHALL stay filed with the `Split from #n` line, and `fx split` SHALL warn. #n SHALL stay open, keep `fx: split`, and stay off the queue. A sub-issue already filed for this split SHALL NOT be filed again. When #n has no split, `fx split` SHALL say so and exit `1`.

#### Scenario: Filing after an --all run
- **WHEN** `fx triage --all` ended #12 in `split` with three sub-issues and a person runs `fx split 12`
- **THEN** three issues are created, each linked to #12, and #12 is still open with `fx: split`

#### Scenario: Link fails
- **WHEN** the repository has no sub-issues and the link call fails
- **THEN** the issue is still created with `Split from #12` in its body and fx warns

#### Scenario: Run twice
- **WHEN** `fx split 12` has already filed all its sub-issues
- **THEN** it files nothing and says they are filed

#### Scenario: Not a split
- **WHEN** #12's latest verdict is `ready`
- **THEN** `fx split 12` says #12 has no split and exits `1`
