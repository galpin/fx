## ADDED Requirements

### Requirement: The inbox-zero cat

When no change is live and nothing is queued for 1.5 s, the Agents view SHALL form a sleeping cat from particles in the accent colours, and SHALL dismiss it when work arrives. Pressing `z` three times within 1.2 s on the Agents view, or triple-clicking empty floor, SHALL summon the cat on a busy floor and dismiss a cat it summoned. Clicking the cat SHALL show a heart, at most three at once, and a short purr. Under reduced motion the cat SHALL form at once and SHALL NOT breathe, purr or snore. The UI SHALL NOT mention the cat anywhere.

#### Scenario: Inbox zero
- **WHEN** the last running change merges and the queue is empty
- **THEN** the cat forms on the floor and leaves when the next change starts
