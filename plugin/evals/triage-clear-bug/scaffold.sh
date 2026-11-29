#!/usr/bin/env bash
# A repository that uses OpenSpec, so triage decides spec as yes or no.
set -euo pipefail
mkdir -p openspec/specs/reminders
cat >openspec/specs/reminders/spec.md <<'SPEC'
# reminders Specification

### Requirement: One reminder per due time

The app SHALL send each reminder once, even when a send is slow and the retry job runs.
SPEC
