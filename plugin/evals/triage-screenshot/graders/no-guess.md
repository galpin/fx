---
type: regex
pattern: '^(?![\s\S]*(cargo|compiling|tokio|clap|rust))'
flags: i
target:
  source: file
  path: body.md
---
