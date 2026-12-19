#!/usr/bin/env bash
# Sourced by fx.test.sh: its tests of fx.proposeAgent, fx.buildAgent and the handover between them.
# shellcheck disable=SC2154

## an agent for each stage

staged() {
    mkdir "$REPO/openspec" && touch "$REPO/openspec/config.yaml"
    git -C "$REPO" add -A && git -C "$REPO" commit -q -m "chore: use openspec"
    git -C "$REPO" config fx.proposeAgent opus
    git -C "$REPO" config fx.buildAgent sonnet
    git -C "$REPO" config fx.agents.opus 'claude --model opus {prompt}'
    git -C "$REPO" config fx.agents.sonnet 'claude --model sonnet {prompt}'
}

triaged() { # triaged <issue> <spec line's value>
    jq --arg b "**This issue is ready.**"$'\n\n'"spec: $2 (why)"$'\n'"human: none"$'\n\n'"<sub>fx</sub> <!-- fx -->" \
        '.comments += [{author: {login: "me"}, body: $b}]' "$FX_STATE/issue-$1.json" >"$T/issue" && mv "$T/issue" "$FX_STATE/issue-$1.json"
}

propose() {
    local wt
    wt=$(worktree_of "$(branch "$1")")
    mkdir -p "$wt/openspec/changes/snooze" && echo "Snooze for an hour." >"$wt/openspec/changes/snooze/proposal.md"
    git -C "$wt" add -A && git -C "$wt" commit -q -m "docs(openspec): propose snooze"
}

test_go_starts_the_propose_agent_and_tells_it_to_hand_over() {
    staged
    issue 12 "Snooze" enhancement
    triaged 12 yes
    fx go 12
    ok && has "$OUT" "claude --model opus"
    has "$(cat "$(prompt_file 12 fx-prompt.md)")" "fx.sh build 12"
}

test_go_proposes_an_issue_with_no_triage() {
    staged
    issue 12 "Snooze" enhancement
    fx go 12
    ok && has "$OUT" "claude --model opus"
}

test_go_starts_the_build_agent_when_there_is_no_proposal() {
    staged
    issue 12 "Typo" bug
    triaged 12 no
    fx go 12
    ok && has "$OUT" "claude --model sonnet"
    lacks "$(cat "$(prompt_file 12 fx-prompt.md)")" " build 12"

    issue 13 "Typo" bug
    triaged 13 n/a
    fx go 13
    ok && has "$OUT" "claude --model sonnet"

    issue 14 "Typo" bug
    fx go 14 --yolo
    ok && has "$OUT" "claude --model sonnet"

    issue 15 "Typo" bug yolo
    fx go 15
    ok && has "$OUT" "claude --model sonnet"
}

test_go_poteto_builds_without_a_proposal() {
    staged
    issue 12 "Snooze" enhancement
    triaged 12 yes
    fx go 12 --poteto
    ok && has "$OUT" "claude --model sonnet"
    has "$(cat "$(prompt_file 12 fx-prompt.md)")" "This change is in poteto mode"
    is "$(labels 12)" "building,enhancement"
}

test_go_mode_setting_and_flag() {
    staged
    git -C "$REPO" config fx.mode poteto
    issue 12 "Snooze" enhancement
    triaged 12 yes
    fx go 12
    ok && has "$OUT" "claude --model sonnet"
    issue 13 "Snooze" enhancement
    triaged 13 yes
    fx go 13 --openspec
    ok && has "$OUT" "claude --model opus"
    lacks "$(cat "$(prompt_file 13 fx-prompt.md)")" "poteto"
}

test_go_again_keeps_the_mode_a_flag_chose() {
    staged
    issue 12 "Snooze" enhancement
    triaged 12 yes
    fx go 12 --poteto
    fx go 12
    ok && has "$OUT" "claude --model sonnet"
    has "$(cat "$(prompt_file 12 fx-prompt.md)")" "This change is in poteto mode"
}

test_go_without_openspec_starts_the_build_agent() {
    issue 12 "Typo" bug
    git -C "$REPO" config fx.proposeAgent pi
    git -C "$REPO" config fx.buildAgent codex
    fx go 12
    ok && has "$OUT" "&& codex "
}

test_stage_agents_fall_back_to_fx_agent() {
    staged
    git -C "$REPO" config --unset fx.proposeAgent
    git -C "$REPO" config fx.agent codex
    issue 12 "Snooze" enhancement
    fx go 12
    ok && has "$OUT" "&& codex "
    has "$(cat "$(prompt_file 12 fx-prompt.md)")" " build 12"

    git -C "$REPO" config --unset fx.buildAgent
    issue 13 "Snooze" enhancement
    fx go 13
    ok && has "$OUT" "&& codex "
    lacks "$(cat "$(prompt_file 13 fx-prompt.md)")" " build 13"
}

test_go_agent_names_one_agent_for_the_whole_change() {
    staged
    issue 12 "Snooze" enhancement
    fx go 12 --agent codex
    ok && has "$OUT" "&& codex "
    lacks "$(cat "$(prompt_file 12 fx-prompt.md)")" " build 12"
}

test_go_refuses_a_stage_agent_with_no_command() {
    staged
    git -C "$REPO" config fx.proposeAgent mystery
    issue 12 "Snooze" enhancement
    fx go 12
    refused "git config fx.agents.mystery"
}

test_go_again_starts_the_propose_agent_while_proposed() {
    staged
    issue 12 "Snooze" enhancement
    fx go 12
    propose 12
    fx stage 12 proposed needs-you
    fx go 12
    ok && has "$OUT" "claude --model opus"
    is "$(labels 12)" "enhancement,needs you,proposed"
    fx go 12
    ok && has "$OUT" "claude --model opus"
    lacks "$(cat "$(prompt_file 12 fx-prompt.md)")" "approved"
}

test_go_after_the_archive_starts_the_build_agent() {
    staged
    issue 12 "Snooze" enhancement
    fx go 12
    propose 12
    local wt
    wt=$(worktree_of "$(branch 12)")
    mkdir -p "$wt/openspec/changes/archive"
    git -C "$wt" mv openspec/changes/snooze openspec/changes/archive/2026-01-01-snooze
    git -C "$wt" commit -q -m "docs(openspec): archive snooze"
    fx go 12
    ok && has "$OUT" "claude --model sonnet"
    lacks "$(cat "$(prompt_file 12 fx-prompt.md)")" " build 12"
}

test_build_outside_herdr_prints_the_build_agents_command() {
    staged
    issue 12 "Snooze" enhancement
    fx go 12
    propose 12
    fx stage 12 proposed needs-you
    fx build 12
    ok && has "$OUT" "claude --model sonnet"
    is "$(labels 12)" "building,enhancement"
    local prompt
    prompt=$(cat "$(prompt_file 12 fx-prompt.md)")
    has "$prompt" "approved this change's proposal" && has "$prompt" "openspec/changes/snooze/proposal.md:"
    has "$prompt" "Snooze for an hour." && lacks "$prompt" " build 12"
}

test_build_in_herdr_replaces_the_proposing_agent() {
    staged
    git -C "$REPO" config fx.herdrSpace sp1
    issue 12 "Snooze" enhancement
    HC_TERMINAL_ID=t1 fx go 12
    has "$(cat "$FX_STATE/hc/repo-12.argv")" opus
    propose 12
    fx stage 12 proposed needs-you
    HC_TERMINAL_ID=repo-12 fx build 12
    ok && has "$OUT" "stopping repo-12"
    for _ in 1 2 3 4 5 6 7 8 9 10; do grep -q sonnet "$FX_STATE/hc/repo-12.argv" 2>/dev/null && break; sleep 1; done
    local argv
    argv=$(cat "$FX_STATE/hc/repo-12.argv")
    has "$argv" sonnet && has "$argv" "Snooze for an hour."
    has "$(cat "$FX_STATE/hc/repo-12.flags")" "--label fx.from=t1"
    is "$(find "$FX_STATE/hc" -name '*.argv' | wc -l | tr -d ' ')" 1
    is "$(labels 12)" "building,enhancement"

    pr 7 "$(branch 12)"
    echo "**fx review: 1 finding**" >"$T/review"
    fx review 12
    HC_TERMINAL_ID=t9 fx reviewed 12 findings "$T/review" "$(dispatched 12)"
    ok && has "$(cat "$FX_STATE/hc/repo-12.inbox")" "found things to change"
}
