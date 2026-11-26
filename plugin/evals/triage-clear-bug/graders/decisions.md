---
type: regex
pattern: 'spec: (yes|no) \([^)]+\)[\s\S]*human: (none|merge|full) \([^)]+\)'
target:
  source: file
  path: comment.md
---
