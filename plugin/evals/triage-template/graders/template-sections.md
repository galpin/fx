---
type: regex
pattern: '## Summary[\s\S]*## Outcome[\s\S]*## Acceptance[\s\S]*## Out of scope'
target:
  source: file
  path: body.md
---
