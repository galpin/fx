#!/usr/bin/env bash
# Runs the plugin's evals with `claude plugin eval`, passing on any of its options, such as
# --case trigger-go or --runs 1. Results end up in plugin/evals/results/. Evals run real agents on
# your account and cost money. The review case needs the shell, granted with
# --allow-tools "Bash(git *)" "Bash(python3 *)", and the triage-screenshot case with --allow-tools Bash,
# which Claude Code only allows inside its sandbox: on Linux, install bubblewrap and socat first.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
exec claude plugin eval "$here/plugin" --trust-plugin --no-publish --scaffold --allow-tools Write "$@"
