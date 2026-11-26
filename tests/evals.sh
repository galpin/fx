#!/usr/bin/env bash
# Runs the plugin's evals with `claude plugin eval`, passing on any of its options, such as
# --case trigger-go or --runs 1. Claude Code won't load fx without the plugins it depends on, which
# an eval session can't install, so the evals run on a copy of the plugin without its dependency
# list. Results end up in plugin/evals/results/. Evals run real agents on your account and cost money.
# The review case needs the shell, granted with --allow-tools "Bash(git *)" "Bash(python3 *)", which
# Claude Code only allows inside its sandbox: on Linux, install bubblewrap and socat first.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
copy=$(mktemp -d)/fx
trap 'rm -rf "$(dirname "$copy")"' EXIT
cp -R "$here/plugin" "$copy"
rm -rf "$copy/evals/results"
jq 'del(.dependencies)' "$here/plugin/.claude-plugin/plugin.json" >"$copy/.claude-plugin/plugin.json"
status=0
claude plugin eval "$copy" --trust-plugin --no-publish --scaffold --allow-tools Write "$@" || status=$?
if [[ -d $copy/evals/results ]]; then
    mkdir -p "$here/plugin/evals/results"
    cp -R "$copy/evals/results/." "$here/plugin/evals/results/"
fi
exit "$status"
