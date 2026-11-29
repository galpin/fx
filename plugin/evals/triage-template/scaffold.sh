#!/usr/bin/env bash
# A repository whose .fx/triage-issue.md gives features an Acceptance section in place of Done when.
set -euo pipefail
mkdir -p .fx
cat >.fx/triage-issue.md <<'MD'
| Kind | Sections |
| --- | --- |
| feature | Summary, Outcome, Acceptance, Out of scope |
MD
