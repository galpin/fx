#!/usr/bin/env bash
# Tests plugin/scripts/fx.sh against the fakes in tests/fakes: gh keeps issues and pull requests as
# JSON files, hc keeps a file per terminal, and claude and codex record their arguments. Each test
# gets a fresh repository with a bare origin. Needs bash, git and jq. Run: bash tests/fx.test.sh
# FX_BASH chooses the bash that runs fx.sh, such as macOS's /bin/bash 3.2.
set -uo pipefail

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
FX=$HERE/../plugin/scripts/fx.sh
export GIT_AUTHOR_NAME=fx GIT_AUTHOR_EMAIL=fx@example.com GIT_COMMITTER_NAME=fx GIT_COMMITTER_EMAIL=fx@example.com
export GIT_CONFIG_GLOBAL=/dev/null

setup() {
    T=$(mktemp -d)
    # The origin is named after the repository, as fx names its terminals: repo-12.
    export FX_STATE=$T/state FX_ORIGIN=$T/repo.git HOME=$T/home
    export PATH=$HERE/fakes:$ORIGINAL_PATH BROWSER=browser
    unset HC_TERMINAL_ID FX_NO_BROWSER FX_HOME FACTORY_HOME
    mkdir -p "$FX_STATE" "$HOME"
    printf '%s\n' bug enhancement performance documentation chore question "ready" "building" \
        "proposed" "ready to merge" "merged" "needs you" "yolo" "needs info" "parent" >"$FX_STATE/labels"
    git init -q --bare "$FX_ORIGIN"
    REPO=$T/repo
    git init -q -b main "$REPO"
    git -C "$REPO" commit -q --allow-empty -m init
    git -C "$REPO" remote add origin "$FX_ORIGIN"
    git -C "$REPO" push -q origin main
}

issue() { # issue <number> <title> [label...]
    local n=$1 title=$2
    shift 2
    jq -n --argjson n "$n" --arg t "$title" --args '{number: $n, title: $t, body: "It sends twice & breaks $HOME, `date` and \"quotes\".", state: "OPEN", labels: [$ARGS.positional[] | {name: .}], comments: []}' "$@" \
        >"$FX_STATE/issue-$n.json"
}

pr() { # pr <number> <branch> [draft]
    jq -n --argjson n "$1" --arg b "$2" --argjson d "${3:-true}" '{number: $n, headRefName: $b, baseRefName: "main", isDraft: $d, state: "OPEN", comments: []}' >"$FX_STATE/pr-$1.json"
}

fx() { # runs fx.sh in the repository, or in $IN; sets OUT and STATUS
    if OUT=$(cd "${IN:-$REPO}" && "${FX_BASH:-bash}" "$FX" "$@" 2>&1); then STATUS=0; else STATUS=$?; fi
}

labels() { jq -r '[.labels[].name] | sort | join(",")' "$FX_STATE/issue-$1.json"; }
worktree_of() { git -C "$REPO" worktree list --porcelain | awk -v b="branch refs/heads/$1" '/^worktree /{p=substr($0,10)} $0==b{print p}'; }
branch() { git -C "$REPO" branch --list "fx/$1-*" --format='%(refname:short)'; }
dispatched() { cat "$(prompt_file "$1" fx-review-sha)" 2>/dev/null || git -C "$(worktree_of "$(branch "$1")")" rev-parse HEAD; }
prompt_file() { echo "$(git -C "$(worktree_of "$(branch "$1")")" rev-parse --absolute-git-dir)/$2"; }

fail() { printf '    %s\n' "$@" >&2; return 1; }
is() { [[ $1 == "$2" ]] || fail "expected: $2" "got:      $1"; }
has() { [[ $1 == *"$2"* ]] || fail "expected to contain: $2" "in: $1"; }
lacks() { [[ $1 != *"$2"* ]] || fail "expected not to contain: $2" "in: $1"; }
ok() { is "$STATUS" 0 || fail "output: $OUT"; }
refused() { [[ $STATUS != 0 ]] || fail "expected a refusal" "output: $OUT"; has "$OUT" "$1"; }

## go

test_go_prints_a_command_that_passes_the_prompt_intact() {
    issue 12 "Reminders send twice" bug "ready"
    git -C "$REPO" config fx.shell bash
    fx go 12
    ok && has "$OUT" "start fx #12 in a new terminal, with bash or zsh"
    is "$(branch 12)" fx/12-reminders-send-twice
    is "$(labels 12)" "bug,building"
    local command
    command=$(sed -n 's/^  cd /cd /p' <<<"$OUT")
    (bash -c "$command")
    is "$(cat "$FX_STATE/agent/0")" -n
    is "$(cat "$FX_STATE/agent/1")" "fx #12"
    has "$(cat "$FX_STATE/agent/2")" 'It sends twice & breaks $HOME, `date` and "quotes".'
    has "$(cat "$FX_STATE/agent/2")" "skills/go/references/change.md"
}

test_go_makes_the_worktree_under_fx_home() {
    issue 12 "Reminders send twice" bug
    git -C "$REPO" config fx.shell bash
    FACTORY_HOME=$T/factory fx go 12
    ok && has "$(worktree_of "$(branch 12)")" "/home/.fx/${T##*/}__repo/worktrees/12"
    issue 13 "Snooze is lost" bug
    FX_HOME=$T/elsewhere fx go 13
    ok && has "$(worktree_of "$(branch 13)")" "/elsewhere/${T##*/}__repo/worktrees/13"
}

test_go_in_herdr_opens_a_tab() {
    issue 12 "Reminders send twice" bug
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx go 12
    ok && has "$OUT" "fx #12 started in a new herdr tab"
    is "$(cat "$FX_STATE/hc/repo-12")" running
    has "$(cat "$FX_STATE/hc/repo-12.flags")" "--label herdr.space=sp1"
    has "$(cat "$FX_STATE/hc/repo-12.flags")" "--label fx.title=Reminders send twice"
    is "$(sed -n 1p "$FX_STATE/hc/repo-12.argv")" claude
}

test_go_in_herdr_without_a_space_exits_3() {
    issue 12 "Reminders send twice" bug
    HC_TERMINAL_ID=t1 fx go 12
    is "$STATUS" 3 && has "$OUT" "git config fx.herdrSpace"
    is "$(branch 12)" ""
}

test_go_leaves_a_running_agent_alone() {
    issue 12 "Reminders send twice" bug
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx go 12
    HC_TERMINAL_ID=t1 fx go 12
    ok && has "$OUT" "already running in herdr as repo-12"
}

test_go_refuses_closed_parent_and_needs_info_issues() {
    issue 12 "Parent" "parent"
    fx go 12
    refused "is a parent"
    issue 13 "Unclear" "needs info"
    fx go 13
    refused "needs information first"
}

test_go_yolo_tells_the_agent_and_labels_the_issue() {
    issue 12 "Typo" bug
    fx go 12 --yolo --agent codex
    ok && has "$OUT" "as a yolo change"
    is "$(labels 12)" "bug,building,yolo"
    has "$(cat "$(prompt_file 12 fx-prompt.md)")" "This is a yolo change"
    has "$OUT" "&& codex "
}

test_go_refuses_a_bad_mode() {
    issue 12 "Typo" bug
    fx go 12 --openspec
    refused "openspec init"
    is "$(branch 12)" ""
    git -C "$REPO" config fx.mode spec
    fx go 12
    refused "set it to openspec or poteto"
    fx go 12 --openspec --poteto
    refused "usage"
    fx review 12 --poteto
    refused "usage"
}

test_go_without_yolo_says_nothing_of_it() {
    issue 12 "Typo" bug
    fx go 12
    lacks "$(cat "$(prompt_file 12 fx-prompt.md)")" yolo
}

test_go_on_windows_prints_a_powershell_command() {
    issue 12 "Typo" bug
    PATH=$HERE/fakes/windows:$PATH fx go 12
    ok && has "$OUT" "start fx #12 in a new PowerShell terminal"
    has "$OUT" "Set-Location -LiteralPath '"
    has "$OUT" "claude -n 'fx #12' 'Your instructions and the GitHub issue to work on are in "
}

test_go_knows_how_to_start_pi() {
    issue 12 "Typo" bug
    fx go 12 --agent pi
    ok && has "$OUT" "&& pi --name \"fx #12\" \"\$(cat "
}

test_go_refuses_an_unknown_agent_and_launcher() {
    issue 12 "Typo" bug
    fx go 12 --agent grok
    refused "git config fx.agents.grok"
    git -C "$REPO" config fx.launcher tmux
    fx go 12
    refused "set it to herdr or print"
}

## stage and labels

test_stage_keeps_yolo_and_adds_needs_you() {
    issue 12 "Typo" bug "building" "yolo"
    fx stage 12 proposed needs-you
    ok && is "$(labels 12)" "bug,needs you,proposed,yolo"
    fx stage 12 building
    is "$(labels 12)" "bug,building,yolo"
}

test_init_creates_only_missing_labels() {
    printf '%s\n' BUG "Ready" >"$FX_STATE/labels"
    fx init
    ok && lacks "$OUT" "bug," && lacks "$OUT" "ready,"
    has "$OUT" "yolo"
    fx init
    is "$OUT" "labels: all there"
}

test_init_renames_prefixed_labels() {
    grep -vxF -e building -e "needs you" "$FX_STATE/labels" >"$T/labels"
    printf '%s\n' "fx: Building" "fx: needs you" >>"$T/labels"
    mv "$T/labels" "$FX_STATE/labels"
    issue 12 "Typo" bug "fx: Building" "fx: needs you"
    fx init
    ok && has "$OUT" "renamed labels: building, needs you"
    is "$(labels 12)" "bug,building,needs you"
    lacks "$(cat "$FX_STATE/labels")" "fx: "
    fx init
    is "$OUT" "labels: all there"
}

test_init_merges_prefixed_labels_into_existing_ones() {
    printf '%s\n' "fx: ready" >>"$FX_STATE/labels"
    issue 12 "Open" bug "fx: ready"
    issue 13 "Closed" bug "fx: ready"
    jq '.state = "CLOSED"' "$FX_STATE/issue-13.json" >"$T/13" && mv "$T/13" "$FX_STATE/issue-13.json"
    issue 14 "Other" bug
    pr 15 fx/12-open
    jq '.labels = [{name: "fx: ready"}]' "$FX_STATE/pr-15.json" >"$T/15" && mv "$T/15" "$FX_STATE/pr-15.json"
    fx init
    ok && has "$OUT" "merged labels into existing ones: ready"
    is "$(labels 12)" "bug,ready"
    is "$(labels 13)" "bug,ready"
    is "$(labels 14)" "bug"
    is "$(jq -r '[.labels[].name] | join(",")' "$FX_STATE/pr-15.json")" "ready"
    lacks "$(cat "$FX_STATE/labels")" "fx: "
    fx init
    is "$OUT" "labels: all there"
}

test_init_gives_the_repositorys_own_labels_fxs_spelling() {
    grep -vxF -e ready -e parent "$FX_STATE/labels" >"$T/labels"
    printf '%s\n' Ready "fx: ready" Parent >>"$T/labels"
    mv "$T/labels" "$FX_STATE/labels"
    issue 12 "Old" bug "fx: ready"
    issue 13 "Own" bug Ready
    issue 14 "Big" enhancement Parent
    fx init
    ok && has "$OUT" "merged labels into existing ones: ready"
    has "$OUT" "renamed labels: parent, ready"
    lacks "$(cat "$FX_STATE/labels")" "Ready"
    is "$(labels 12)" "bug,ready"
    fx stage 13 building
    ok && is "$(labels 13)" "bug,building"
    fx go 14
    refused "#14 is a parent"
}

test_stage_keeps_labels_that_are_not_stages() {
    issue 12 "Typo" bug urgent ready
    fx stage 12 building
    ok && is "$(labels 12)" "bug,building,urgent"
}

## review

test_review_needs_a_pull_request_and_committed_work() {
    issue 12 "Typo" bug
    fx go 12
    fx review 12
    refused "no open pull request"
    pr 7 "$(branch 12)"
    touch "$(worktree_of "$(branch 12)")/stray"
    fx review 12
    refused "uncommitted changes"
}

test_review_starts_its_own_agent_with_the_review_agent() {
    issue 12 "Typo" bug
    fx go 12
    pr 7 "$(branch 12)"
    git -C "$REPO" config fx.reviewAgent codex
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx review 12
    ok && has "$OUT" "review #12 started in a new herdr tab"
    is "$(sed -n 1p "$FX_STATE/hc/repo-12-rv.argv")" codex
    has "$(cat "$FX_STATE/hc/repo-12-rv.argv")" "skills/review/references/reviewing.md"
}

test_review_starts_under_a_live_change_agent() {
    issue 12 "Typo" bug
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx go 12
    pr 7 "$(branch 12)"
    HC_TERMINAL_ID=t1 fx review 12
    ok && has "$OUT" "review #12 started in herdr under repo-12"
    local flags
    flags=$(cat "$FX_STATE/hc/repo-12-rv.flags")
    has "$flags" "--parent repo-12" && has "$flags" "--outlive-parent" && has "$flags" "--no-notify"
    lacks "$flags" "--no-parent" && lacks "$flags" "herdr.space" && lacks "$flags" "herdr.tab"
}

test_review_gets_its_own_tab_when_the_change_agent_has_finished() {
    issue 12 "Typo" bug
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx go 12
    echo finished >"$FX_STATE/hc/repo-12"
    pr 7 "$(branch 12)"
    HC_TERMINAL_ID=t1 fx review 12
    ok && has "$OUT" "review #12 started in a new herdr tab"
    local flags
    flags=$(cat "$FX_STATE/hc/repo-12-rv.flags")
    has "$flags" "--no-parent" && has "$flags" "--label herdr.space=sp1" && lacks "$flags" "--parent "
}

test_review_again_goes_to_the_idle_reviewer() {
    issue 12 "Typo" bug "building"
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx go 12
    pr 7 "$(branch 12)"
    HC_TERMINAL_ID=t1 fx review 12
    echo "**fx review: 1 finding**" >"$T/review"
    fx reviewed 12 findings "$T/review" "$(dispatched 12)"
    local first
    first=$(git -C "$(worktree_of "$(branch 12)")" rev-parse HEAD)
    echo "done" >"$FX_STATE/hc/repo-12-rv.status"
    git -C "$(worktree_of "$(branch 12)")" commit -q --allow-empty -m "fix: the finding"
    HC_TERMINAL_ID=t1 fx review 12
    ok && has "$OUT" "asked repo-12-rv to review #12 again"
    has "$(cat "$FX_STATE/hc/repo-12-rv.inbox")" "after your review of $first"
    has "$(cat "$FX_STATE/hc/repo-12-rv.inbox")" "Reviewing again"
    is "$(cat "$(prompt_file 12 fx-review-sha)")" "$(git -C "$(worktree_of "$(branch 12)")" rev-parse HEAD)"
}

test_review_refuses_while_the_reviewer_is_working() {
    issue 12 "Typo" bug
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx go 12
    pr 7 "$(branch 12)"
    HC_TERMINAL_ID=t1 fx review 12
    echo working >"$FX_STATE/hc/repo-12-rv.status"
    local first
    first=$(git -C "$(worktree_of "$(branch 12)")" rev-parse HEAD)
    has "$(cat "$FX_STATE/hc/repo-12-rv.argv")" "at commit $first"
    git -C "$(worktree_of "$(branch 12)")" commit -q --allow-empty -m "fix: meanwhile"
    HC_TERMINAL_ID=t1 fx review 12
    ok && has "$OUT" "already being reviewed in herdr as repo-12-rv"
    [[ ! -f $FX_STATE/hc/repo-12-rv.inbox ]]
    is "$(cat "$(prompt_file 12 fx-review-sha)")" "$first"
}

test_review_with_another_agent_does_not_reuse_the_reviewer() {
    issue 12 "Typo" bug
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx go 12
    pr 7 "$(branch 12)"
    HC_TERMINAL_ID=t1 fx review 12
    echo "done" >"$FX_STATE/hc/repo-12-rv.status"
    HC_TERMINAL_ID=t1 fx review 12 --agent codex
    ok && has "$OUT" "already being reviewed in herdr as repo-12-rv"
    [[ ! -f $FX_STATE/hc/repo-12-rv.inbox ]]
}

test_reviewed_findings_go_to_the_change_agent() {
    issue 12 "Typo" bug "building"
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx go 12
    pr 7 "$(branch 12)"
    fx review 12
    echo "**fx review: 1 finding**" >"$T/review"
    HC_TERMINAL_ID=t1 fx reviewed 12 findings "$T/review" "$(dispatched 12)"
    ok && has "$OUT" "told repo-12"
    has "$(cat "$FX_STATE/hc/repo-12.inbox")" "found things to change"
    has "$(jq -r '.comments[-1].body' "$FX_STATE/pr-7.json")" "<!-- fx:review verdict=findings sha="
    is "$(labels 12)" "bug,building"
}

test_reviewed_clean_marks_it_ready_to_merge() {
    issue 12 "Typo" bug "building"
    fx go 12
    pr 7 "$(branch 12)"
    fx review 12
    echo "**fx review: clean**" >"$T/review"
    fx reviewed 12 clean "$T/review" "$(dispatched 12)"
    ok && has "$OUT" "tell #12's change agent: The review of #12 is clean"
    is "$(jq -r .isDraft "$FX_STATE/pr-7.json")" false
    is "$(labels 12)" "bug,needs you,ready to merge"
}

test_reviewed_clean_tells_the_change_agent() {
    issue 12 "Typo" bug "building"
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx go 12
    pr 7 "$(branch 12)"
    fx review 12
    echo "**fx review: clean**" >"$T/review"
    HC_TERMINAL_ID=t1 fx reviewed 12 clean "$T/review" "$(dispatched 12)"
    ok && has "$OUT" "told repo-12"
    has "$(cat "$FX_STATE/hc/repo-12.inbox")" "merge it with fx:merge 12"
}

moved_on_during_a_review() { # a review dispatched at A, then the worktree and the pull request's head at B
    issue 12 "Typo" bug "building"
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx go 12
    WT=$(worktree_of "$(branch 12)")
    pr 7 "$(branch 12)"
    fx review 12
    A=$(git -C "$WT" rev-parse HEAD)
    git -C "$WT" commit -q --allow-empty -m "fix: meanwhile" && git -C "$WT" push -q origin HEAD
    echo "**fx review**" >"$T/review"
    echo body >"$T/message"
}

test_reviewed_stale_clean_verdict_does_not_make_the_new_commit_ready() {
    moved_on_during_a_review
    HC_TERMINAL_ID=t1 fx reviewed 12 clean "$T/review" "$A"
    ok && has "$OUT" "has moved on to" && has "$OUT" "fx:review 12 reviews the new commit"
    has "$(jq -r '.comments[-1].body' "$FX_STATE/pr-7.json")" "<!-- fx:review verdict=clean sha=$A -->"
    is "$(jq -r .isDraft "$FX_STATE/pr-7.json")" true
    is "$(labels 12)" "bug,building"
    [[ ! -f $FX_STATE/hc/repo-12.inbox ]] || fail "told the change agent: $(cat "$FX_STATE/hc/repo-12.inbox")"
    fx merge 12 "fix: typo" "$T/message"
    refused "commits since its last review"

    fx review 12
    HC_TERMINAL_ID=t1 fx reviewed 12 clean "$T/review" "$(dispatched 12)"
    ok && has "$OUT" "told repo-12"
    has "$(jq -r '.comments[-1].body' "$FX_STATE/pr-7.json")" "sha=$(git -C "$WT" rev-parse HEAD) -->"
    is "$(jq -r .isDraft "$FX_STATE/pr-7.json")" false
    is "$(labels 12)" "bug,needs you,ready to merge"
    has "$(cat "$FX_STATE/hc/repo-12.inbox")" "merge it with fx:merge 12"
    fx merge 12 "fix: typo" "$T/message"
    ok && is "$(jq -r .state "$FX_STATE/pr-7.json")" MERGED
}

test_reviewed_stale_findings_do_not_go_to_the_change_agent() {
    moved_on_during_a_review
    fx label 12 proposed
    HC_TERMINAL_ID=t1 fx reviewed 12 findings "$T/review" "$(dispatched 12)"
    ok && has "$OUT" "has moved on to" && lacks "$OUT" "change agent"
    has "$(jq -r '.comments[-1].body' "$FX_STATE/pr-7.json")" "<!-- fx:review verdict=findings sha=$A -->"
    is "$(labels 12)" "bug,proposed"
    [[ ! -f $FX_STATE/hc/repo-12.inbox ]] || fail "told the change agent: $(cat "$FX_STATE/hc/repo-12.inbox")"
}

test_reviewed_is_stale_when_a_later_review_was_dispatched_meanwhile() {
    moved_on_during_a_review
    fx review 12
    is "$(dispatched 12)" "$(git -C "$WT" rev-parse HEAD)"
    fx reviewed 12 clean "$T/review" "$A"
    ok && has "$OUT" "has moved on to"
    has "$(jq -r '.comments[-1].body' "$FX_STATE/pr-7.json")" "fx review of ${A:0:12}"
    lacks "$(jq -r '.comments[-1].body' "$FX_STATE/pr-7.json")" "fx:review verdict"
    is "$(jq -r .isDraft "$FX_STATE/pr-7.json")" true
    is "$(labels 12)" "bug,building"
    fx merge 12 "fix: typo" "$T/message"
    refused "has no fx review"
}

test_reviewed_does_not_mark_a_commit_fx_never_sent_for_review() {
    moved_on_during_a_review
    fx reviewed 12 clean "$T/review" HEAD
    ok && has "$OUT" "has moved on to"
    lacks "$(jq -r '.comments[-1].body' "$FX_STATE/pr-7.json")" "fx:review verdict"
    is "$(jq -r .isDraft "$FX_STATE/pr-7.json")" true
    is "$(labels 12)" "bug,building"
    fx merge 12 "fix: typo" "$T/message"
    refused "has no fx review"
}

test_reviewed_refuses_a_commit_that_does_not_exist() {
    issue 12 "Typo" bug "building"
    fx go 12
    pr 7 "$(branch 12)"
    fx review 12
    echo "**fx review: clean**" >"$T/review"
    fx reviewed 12 clean "$T/review" 0123456789
    refused "is not a commit of #12"
    is "$(jq -r '.comments | length' "$FX_STATE/pr-7.json")" 0
}

test_reviewed_refuses_a_review_fx_never_dispatched() {
    issue 12 "Typo" bug "building"
    fx go 12
    pr 7 "$(branch 12)"
    echo "**fx review: clean**" >"$T/review"
    fx reviewed 12 clean "$T/review" "$(dispatched 12)"
    refused "run fx:review 12"
    is "$(jq -r '.comments | length' "$FX_STATE/pr-7.json")" 0
    is "$(labels 12)" "bug,building"
}

test_another_repositorys_agent_of_the_same_name_is_left_alone() {
    issue 12 "Typo" bug "building"
    git -C "$REPO" config fx.herdrSpace sp1
    mkdir -p "$FX_STATE/hc" && echo running >"$FX_STATE/hc/repo-12"
    printf -- '--label %s\n' fx.repo=someone/repo fx.issue=12 fx.role=change >"$FX_STATE/hc/repo-12.flags"
    HC_TERMINAL_ID=t1 fx go 12
    ok && has "$OUT" "fx #12 started in a new herdr tab"
    local mine
    mine=$(sed -n 's/^  terminal: //p' <<<"$OUT")
    [[ -n $mine && $mine != repo-12 ]] || fail "started as $mine"
    lacks "$(cat "$FX_STATE/hc/$mine.flags")" "--name"
    pr 7 "$(branch 12)"
    fx review 12
    echo "**fx review: 1 finding**" >"$T/review"
    HC_TERMINAL_ID=t1 fx reviewed 12 findings "$T/review" "$(dispatched 12)"
    ok && has "$OUT" "told $mine"
    [[ ! -f $FX_STATE/hc/repo-12.inbox ]] || fail "told the other repository's agent"
    HC_TERMINAL_ID=t1 fx drop 12
    ok && has "$OUT" "stopped $mine" && lacks "$OUT" "repo-12"
    is "$(cat "$FX_STATE/hc/repo-12")" running
}

test_go_refuses_beside_its_agent_from_an_older_fx() {
    issue 12 "Typo" bug "building"
    fx go 12
    git -C "$REPO" config fx.herdrSpace sp1
    echo running >"$FX_STATE/hc/repo-12"
    printf -- '--cwd %s\n--label fx.issue=12\n' "$(worktree_of "$(branch 12)")" >"$FX_STATE/hc/repo-12.flags"
    HC_TERMINAL_ID=t1 fx go 12
    refused "repo-12, started by an older fx, is still running"
    is "$(find "$FX_STATE/hc" -name '*.argv' | wc -l | tr -d ' ')" 0
}

## merge

ready_to_merge() { # a change with a proposal, pushed, with a clean review of its head
    issue 12 "Snooze" enhancement "building"
    fx go 12
    WT=$(worktree_of "$(branch 12)")
    mkdir -p "$WT/openspec/changes/snooze" && echo p >"$WT/openspec/changes/snooze/proposal.md"
    git -C "$WT" add -A && git -C "$WT" commit -q -m "docs(spec): propose snooze" && git -C "$WT" push -q origin HEAD
    pr 7 "$(branch 12)"
    fx review 12
    echo "**fx review: clean**" >"$T/review"
    fx reviewed 12 clean "$T/review" "$(dispatched 12)"
    echo "Why it matters." >"$T/message"
}

test_merge_refuses_without_a_clean_review_of_the_head() {
    issue 12 "Snooze" enhancement
    fx go 12
    pr 7 "$(branch 12)"
    echo body >"$T/message"
    fx merge 12 "feat(reminders): snooze" "$T/message"
    refused "has no fx review"
    fx review 12
    echo "**fx review: 1 finding**" >"$T/review"
    fx reviewed 12 findings "$T/review" "$(dispatched 12)"
    fx merge 12 "feat(reminders): snooze" "$T/message"
    refused "found things to change"
    fx reviewed 12 clean "$T/review" "$(dispatched 12)"
    local wt
    wt=$(worktree_of "$(branch 12)")
    git -C "$wt" commit -q --allow-empty -m "fix: later" && git -C "$wt" push -q origin HEAD
    fx merge 12 "feat(reminders): snooze" "$T/message"
    refused "commits since its last review"
}

test_merge_refuses_bad_subjects_and_failing_checks() {
    ready_to_merge
    fx merge 12 "Added snooze" "$T/message"
    refused "isn't a Conventional Commit"
    fx merge 12 "feat: $(printf 'x%.0s' {1..80})" "$T/message"
    refused "keep it to 72"
    echo '[{"bucket": "fail"}]' >"$FX_STATE/checks"
    fx merge 12 "feat(reminders): snooze" "$T/message"
    refused "checks that failed"
}

test_merge_archives_merges_and_cleans_up() {
    ready_to_merge
    fx merge 12 "feat(reminders): snooze from the notification" "$T/message"
    ok && has "$OUT" "archived snooze"
    is "$(jq -r .state "$FX_STATE/pr-7.json")" MERGED
    is "$(jq -r .mergedAs.subject "$FX_STATE/pr-7.json")" "feat(reminders): snooze from the notification"
    has "$(jq -r .mergedAs.body "$FX_STATE/pr-7.json")" "Fixes #12"
    is "$(labels 12)" "enhancement,merged"
    is "$(branch 12)" ""
    is "$(git -C "$REPO" worktree list | grep -c fx/12)" 0
    is "$(git -C "$REPO" log -1 --format=%s main)" "feat(reminders): snooze from the notification"
    is "$(git -C "$REPO" status --porcelain)" ""
}

test_merge_runs_again_after_github_refuses_it_past_the_archive() {
    ready_to_merge
    touch "$FX_STATE/merge-refused"
    fx merge 12 "feat(reminders): snooze" "$T/message"
    refused "run fx:merge 12 again"
    is "$(git -C "$WT" log -1 --format=%s)" "chore(spec): archive snooze"
    fx merge 12 "feat(reminders): snooze" "$T/message"
    ok && has "$OUT" "merged pull request #7"
    is "$(jq -r .state "$FX_STATE/pr-7.json")" MERGED
}

test_merge_refuses_other_commits_after_the_archive() {
    ready_to_merge
    touch "$FX_STATE/merge-refused"
    fx merge 12 "feat(reminders): snooze" "$T/message"
    echo x >"$WT/openspec/notes" && echo x >"$WT/code"
    git -C "$WT" add code openspec/notes && git -C "$WT" commit -q -m "chore(spec): archive more" && git -C "$WT" push -q origin HEAD
    fx merge 12 "feat(reminders): snooze" "$T/message"
    refused "commits since its last review"
    git -C "$WT" reset -q --hard HEAD~ && git -C "$WT" push -qf origin HEAD
    echo x >"$WT/openspec/notes"
    git -C "$WT" add openspec/notes && git -C "$WT" commit -q -m "docs(spec): notes" && git -C "$WT" push -q origin HEAD
    fx merge 12 "feat(reminders): snooze" "$T/message"
    refused "commits since its last review"
}

test_merge_skip_checks_passes_each_review_and_check_gate() {
    issue 12 "Snooze" enhancement "building"
    fx go 12
    pr 7 "$(branch 12)"
    echo "Why it matters." >"$T/message"
    fx merge 12 "feat(reminders): snooze" "$T/message"
    refused "has no fx review"
    fx review 12
    echo "**fx review: 1 finding**" >"$T/review"
    fx reviewed 12 findings "$T/review" "$(dispatched 12)"
    git -C "$(worktree_of "$(branch 12)")" commit -q --allow-empty -m "fix: later"
    git -C "$(worktree_of "$(branch 12)")" push -q origin HEAD
    echo '[{"bucket": "fail"}, {"bucket": "pending"}]' >"$FX_STATE/checks"
    fx merge 12 "feat(reminders): snooze" "$T/message" --skip-checks
    ok && has "$OUT" "merged pull request #7"
    is "$(jq -r .state "$FX_STATE/pr-7.json")" MERGED
    is "$(labels 12)" "enhancement,merged"
    is "$(branch 12)" ""
}

test_merge_skip_checks_still_archives_and_keeps_the_worktree_guards() {
    ready_to_merge
    echo '[{"bucket": "fail"}]' >"$FX_STATE/checks"
    echo wip >"$WT/wip"
    fx merge 12 "feat(reminders): snooze" "$T/message" --skip-checks
    refused "uncommitted changes"
    rm "$WT/wip"
    git -C "$WT" commit -q --allow-empty -m "fix: unpushed"
    fx merge 12 "feat(reminders): snooze" "$T/message" --skip-checks
    refused "isn't at the pull request's commit"
    git -C "$WT" push -q origin HEAD
    IN=$WT fx merge "feat(reminders): snooze" "$T/message" --skip-checks
    ok && has "$OUT" "archived snooze"
    is "$(labels 12)" "enhancement,merged"
    is "$(git -C "$REPO" worktree list | grep -c fx/12)" 0
}

test_merge_updates_main_from_another_branch() {
    ready_to_merge
    git -C "$REPO" checkout -q -b other
    fx merge 12 "feat(reminders): snooze" "$T/message"
    ok && lacks "$OUT" "not up to date"
    is "$(git -C "$REPO" rev-parse main)" "$(git -C "$FX_ORIGIN" rev-parse main)"
    is "$(git -C "$REPO" branch --show-current)" other
}

test_merge_still_counts_when_main_cannot_fast_forward() {
    ready_to_merge
    git -C "$REPO" commit -q --allow-empty -m local
    fx merge 12 "feat(reminders): snooze" "$T/message"
    ok && has "$OUT" "your main is not up to date; run git pull"
    is "$(jq -r .state "$FX_STATE/pr-7.json")" MERGED
    is "$(git -C "$REPO" log -1 --format=%s main)" local
    has "$OUT" "merged #12"
}

test_merge_tells_the_live_terminal_that_ran_go() {
    git -C "$REPO" config fx.herdrSpace sp1
    export HC_TERMINAL_ID=t1
    mkdir -p "$FX_STATE/hc" && echo running >"$FX_STATE/hc/t1"
    echo "--label herdr.space=sp1" >"$FX_STATE/hc/t1.flags"
    ready_to_merge
    HC_TERMINAL_ID=repo-12 fx merge 12 "feat(reminders): snooze" "$T/message"
    ok && has "$OUT" "told t1, which started #12"
    is "$(cat "$FX_STATE/hc/t1.inbox")" "#12 merged as feat(reminders): snooze"
}

test_merge_tells_no_one_when_go_ran_in_another_space() {
    git -C "$REPO" config fx.herdrSpace sp1
    export HC_TERMINAL_ID=t1
    mkdir -p "$FX_STATE/hc" && echo running >"$FX_STATE/hc/t1"
    echo "--label herdr.space=sp2" >"$FX_STATE/hc/t1.flags"
    ready_to_merge
    HC_TERMINAL_ID=repo-12 fx merge 12 "feat(reminders): snooze" "$T/message"
    ok && lacks "$OUT" "told t1"
    [[ ! -f $FX_STATE/hc/t1.inbox ]] || fail "sent to a terminal in another space"
}

test_merge_tells_no_one_when_go_ran_here_or_its_terminal_is_gone() {
    git -C "$REPO" config fx.herdrSpace sp1
    export HC_TERMINAL_ID=t1
    mkdir -p "$FX_STATE/hc" && echo running >"$FX_STATE/hc/t1"
    ready_to_merge
    fx merge 12 "feat(reminders): snooze" "$T/message"
    ok && lacks "$OUT" "told t1"
    [[ ! -f $FX_STATE/hc/t1.inbox ]] || fail "sent to the terminal running merge"
    ready_to_merge
    echo finished >"$FX_STATE/hc/t1"
    HC_TERMINAL_ID=t2 fx merge 12 "feat(reminders): snooze" "$T/message"
    ok && lacks "$OUT" "told t1"
    [[ ! -f $FX_STATE/hc/t1.inbox ]] || fail "sent to a finished terminal"
}

## drop and close

test_drop_cleans_up_from_the_main_checkout() {
    issue 12 "Typo" bug "building" "yolo"
    fx go 12
    pr 7 "$(branch 12)"
    fx drop 12
    ok && has "$OUT" "closed pull request #7" && has "$OUT" "dropped #12"
    is "$(jq -r .state "$FX_STATE/pr-7.json")" CLOSED
    is "$(labels 12)" bug
    is "$(branch 12)" ""
}

on_windows() { [[ $(uname -s) == MINGW* || $(uname -s) == MSYS* ]]; }

test_drop_from_inside_its_worktree() {
    on_windows && return 0 # Windows keeps the worktree; the next test covers that
    issue 12 "Typo" bug
    fx go 12
    local wt
    wt=$(worktree_of "$(branch 12)")
    IN=$wt fx drop
    ok && has "$OUT" "close this session"
    [[ ! -d $wt ]] || fail "the worktree is still there"
}

test_drop_from_inside_its_agent_has_herdr_stop_it_and_clean_up() {
    git -C "$REPO" config fx.herdrSpace sp1
    issue 12 "Typo" bug
    HC_TERMINAL_ID=t1 fx go 12
    local wt
    wt=$(worktree_of "$(branch 12)")
    IN=$wt HC_TERMINAL_ID=repo-12 fx drop
    ok && has "$OUT" "stopping repo-12, which ends this session" && has "$OUT" "fx-remove-12.log"
    has "$(cat "$FX_STATE/hc.log")" "hc [run] [--bg] [--rm] [--no-parent]"
    for _ in 1 2 3 4 5 6 7 8 9 10; do [[ -f $FX_STATE/hc/repo-12 || -n $(branch 12) ]] || break; sleep 1; done
    [[ ! -f $FX_STATE/hc/repo-12 ]] || fail "the agent's terminal is still there"
    is "$(branch 12)" ""
    on_windows || [[ ! -d $wt ]] || fail "the worktree is still there"
}

test_drop_from_inside_on_windows_leaves_the_worktree_for_later() {
    issue 12 "Typo" bug
    fx go 12
    local wt
    wt=$(worktree_of "$(branch 12)")
    PATH=$HERE/fakes/windows:$PATH IN=$wt fx drop
    ok && has "$OUT" "run fx:drop 12 from the main checkout"
    [[ -d $wt ]] || fail "the worktree was removed"
    fx drop 12
    ok && is "$(branch 12)" ""
}

test_close_refuses_while_there_is_a_change() {
    issue 12 "Typo" bug
    fx go 12
    fx close 12
    refused "drop it first"
    fx drop 12
    fx close 12
    ok && is "$(jq -r .state "$FX_STATE/issue-12.json")" CLOSED
}

## issues and open

test_issues_outside_herdr_shows_each_change() {
    issue 12 "Typo" bug "building"
    issue 13 "Proposal" enhancement "proposed" "needs you"
    issue 14 "Untriaged"
    issue 15 "Yolo" bug "building" "yolo"
    issue 16 "Vague" enhancement "needs info"
    fx go 12
    pr 7 "$(branch 12)"
    fx issues
    ok && has "$OUT" CHANGE
    has "$(grep '^12 ' <<<"$OUT")" "draft PR #7"
    has "$(grep '^13 ' <<<"$OUT")" "needs you: approve its proposal"
    has "$(grep '^14 ' <<<"$OUT")" "fx:triage 14"
    has "$(grep '^15 ' <<<"$OUT")" "yolo: Yolo"
    has "$(grep '^16 ' <<<"$OUT")" "needs you: fx:triage 16"
}

test_issues_json_prints_each_row() {
    issue 12 "Typo" bug "building"
    issue 13 "Proposal" enhancement "proposed" "needs you"
    fx issues --json
    ok && is "$(jq length <<<"$OUT")" 2
    is "$(jq -c '.[] | select(.number == 13) | [.title, .kind, .stage, .needs_you, .next]' <<<"$OUT")" \
        '["Proposal","enhancement","proposed",true,"needs you: approve its proposal, with its agent"]'
    is "$(jq '.[] | select(.number == 12) | .needs_you' <<<"$OUT")" false
}

test_issues_shows_full_titles() {
    issue 12 "A title well over forty characters long, kept whole to its end"
    fx issues
    ok && has "$(grep '^12 ' <<<"$OUT")" "A title well over forty characters long, kept whole to its end"
}

test_issues_inside_herdr_shows_agent_states() {
    issue 12 "Typo" bug "building"
    git -C "$REPO" config fx.herdrSpace sp1
    HC_TERMINAL_ID=t1 fx go 12
    echo blocked >"$FX_STATE/hc/repo-12.status"
    HC_TERMINAL_ID=t1 fx issues
    ok && has "$OUT" AGENT
    has "$(grep '^12 ' <<<"$OUT")" "blocked"
    has "$(grep '^12 ' <<<"$OUT")" "needs you: answer in its tab"
    has "$OUT" "agents' terminals: #12 repo-12"
}

test_open_uses_the_worktree_issue_and_falls_back_to_the_address() {
    issue 12 "Typo" bug
    fx go 12
    IN=$(worktree_of "$(branch 12)") fx open
    ok && is "$OUT" "opened https://github.com/o/r/issues/12"
    FX_NO_BROWSER=1 fx open 12
    has "$OUT" "the issue is at https://github.com/o/r/issues/12"
    fx open
    refused "inside an issue's worktree"
}

## check

# Leaves only git, the system's folders and the named fakes on PATH, so no real agent is found.
only_on_path() {
    local bin=$T/bin fake
    rm -rf "$bin" && mkdir "$bin"
    printf '#!/bin/sh\nexec "%s" "$@"\n' "$(PATH=$ORIGINAL_PATH command -v git)" >"$bin/git"
    chmod +x "$bin/git"
    for fake in "$@"; do cp "$HERE/fakes/$fake" "$bin/"; done
    PATH=$bin:/usr/bin:/bin
}

skills() { # skills <folder> <skill...>
    local dir=$1 name
    shift
    for name in "$@"; do mkdir -p "$dir/$name" && : >"$dir/$name/SKILL.md"; done
}

row() { grep "^$1 " <<<"$OUT"; }

test_check_finds_pi_packages_and_misses_openspec() {
    only_on_path pi gh openspec
    mkdir "$REPO/openspec"
    skills "$HOME/.pi/agent/git/github.com/painhardcore/pstack/skills" create-verification-skill no-comments unslop
    skills "$HOME/.pi/agent/npm/node_modules/ponytail/skills" ponytail-review
    fx check
    [[ $STATUS != 0 ]] || fail "expected check to fail" "$OUT"
    has "$(head -1 <<<"$OUT")" " pi"
    lacks "$(head -1 <<<"$OUT")" claude
    has "$(row no-comments)" " ok"
    has "$(row ponytail-review)" " ok"
    has "$(row openspec-propose)" " missing"
}

test_check_finds_skills_in_the_folders_pi_reads() {
    only_on_path pi gh openspec
    mkdir "$REPO/openspec"
    skills "$REPO/.pi/skills" openspec-propose openspec-apply-change openspec-verify-change
    skills "$REPO/.agents/skills" create-verification-skill
    skills "$HOME/.agents/skills" no-comments
    skills "$HOME/.pi/agent/skills" unslop ponytail-review
    fx check
    ok
}

test_check_needs_poteto_mode_only_when_it_is_the_default() {
    only_on_path pi gh
    skills "$HOME/.agents/skills" create-verification-skill no-comments unslop ponytail-review
    fx check
    ok && lacks "$OUT" poteto-mode
    git -C "$REPO" config fx.mode poteto
    fx check
    [[ $STATUS != 0 ]] || fail "expected check to fail" "$OUT"
    has "$(row poteto-mode)" " missing"
}

test_check_needs_openspec_only_with_an_openspec_folder() {
    only_on_path pi gh
    skills "$HOME/.agents/skills" create-verification-skill no-comments unslop ponytail-review
    fx check
    ok
    lacks "$OUT" openspec-propose
    has "$OUT" "openspec  not needed: this repository has no openspec folder"
    mkdir "$REPO/openspec"
    fx check
    [[ $STATUS != 0 ]] || fail "expected check to fail" "$OUT"
    has "$(row openspec-propose)" " missing"
    has "$OUT" "openspec  missing"
}

test_check_shows_pi_only_when_it_is_on_path() {
    only_on_path claude gh
    fx check
    has "$(head -1 <<<"$OUT")" claude
    lacks "$(head -1 <<<"$OUT")" " pi"
    only_on_path gh
    fx check
    has "$OUT" "none of claude, codex and pi is on PATH, so all are shown"
    has "$OUT" "claude    codex     pi"
}

test_check_warns_when_pi_cannot_show_questions_as_blocked() {
    only_on_path pi gh openspec
    skills "$HOME/.pi/agent/skills" create-verification-skill no-comments unslop ponytail-review openspec-propose openspec-apply-change openspec-verify-change
    fx check
    ok
    has "$OUT" "rpiv-ask-user-question     missing: optional; pi asks its questions in chat. Install it with \`pi install npm:@juicesharp/rpiv-ask-user-question\`"
    has "$OUT" "pi-herdr-ask-user-bridge   missing: optional; in herdr, a pi agent waiting on a question doesn't show as blocked. Install it with \`pi install npm:pi-herdr-ask-user-bridge\`"
    mkdir -p "$HOME/.pi/agent/npm/node_modules/@juicesharp/rpiv-ask-user-question" "$HOME/.pi/agent/git/github.com/wermarter/pi-herdr-ask-user-bridge"
    fx check
    has "$OUT" "rpiv-ask-user-question     ok"
    has "$OUT" "pi-herdr-ask-user-bridge   ok"
    only_on_path claude gh
    fx check
    lacks "$OUT" "rpiv-ask-user-question"
}

test_check_says_pi_reads_the_codex_verify_folder() {
    skills "$REPO/.claude/skills" verify-app
    fx check
    has "$OUT" "Codex and pi read .agents/skills; copy it there too"
    lacks "$OUT" "Claude Code reads only"
}

## cost

native() { if command -v cygpath >/dev/null; then cygpath -m "$1"; else printf '%s' "$1"; fi; }

# Session records as each agent writes them, for a worktree: a Claude Code change agent that worked
# either side of 10:00 with a subagent, each part way through writing a line, a pi session after
# it, and a Codex reviewer. Dollars at the
# prices below: Claude Code $0.05 before 10:00 and $0.06 after, pi its own $0.05, Codex $0.024.
sessions() { # sessions <worktree>
    local wt dir
    wt=$(native "$1")
    cat >"$FX_STATE/prices.json" <<'EOF'
{"sample_spec": {"input_cost_per_token": null},
 "claude-a": {"input_cost_per_token": 0.00001, "output_cost_per_token": 0.0001, "cache_read_input_token_cost": 0.000001,
              "cache_creation_input_token_cost": 0.00002, "cache_creation_input_token_cost_above_1hr": 0.00004, "max_tokens": 1},
 "gpt-x": {"input_cost_per_token": 0.00001, "output_cost_per_token": 0.00002, "cache_read_input_token_cost": 0.000001}}
EOF
    claude_message() { # claude_message <id> <time> <input> <cache read> <hour-long cache write> <output>
        jq -nc --arg id "$1" --arg t "2026-01-01T$2:00.000Z" --argjson i "$3" --argjson cr "$4" --argjson cw "$5" --argjson o "$6" \
            '{type: "assistant", sessionId: "s1", timestamp: $t, message: {id: $id, model: "claude-a", usage: {input_tokens: $i,
                cache_read_input_tokens: $cr, cache_creation_input_tokens: $cw, cache_creation: {ephemeral_1h_input_tokens: $cw}, output_tokens: $o}}}'
    }
    dir=$HOME/.claude/projects/$(printf '%s' "$wt" | tr -c 'A-Za-z0-9' '-')
    mkdir -p "$dir/s1/subagents"
    {
        jq -nc '{type: "user", sessionId: "s1", message: {content: "You are the change agent.\n\n<!-- fx:agent role=change -->"}}'
        jq -nc '{type: "user", sessionId: "s1", message: {content: [{type: "tool_result", content: "<!-- fx:agent role=review -->"}]}}'
        claude_message m1 09:00 1000 10000 500 100
        claude_message m1 09:00 1000 10000 500 100
        claude_message m2 11:00 2000 0 0 300
        jq -nc '{type: "assistant", sessionId: "s1", message: {id: "m9", model: "<synthetic>", usage: {input_tokens: 0, output_tokens: 0}}}'
        printf '{"type": "assistant", "sessionId": "s1", "mess'
    } >"$dir/s1.jsonl"
    { claude_message m3 11:30 1000 0 0 0; printf '{"type": "assis'; } >"$dir/s1/subagents/agent-a.jsonl"
    mkdir -p "${dir}0" && claude_message m4 11:00 9000000 0 0 0 >"${dir}0/s2.jsonl"

    codex_session() { # codex_session <folder it ran in>
        jq -nc --arg wt "$1" '{type: "session_meta", payload: {id: "c1", cwd: $wt}},
            {type: "response_item", payload: {type: "message", role: "user", content: [{type: "input_text", text: "# AGENTS.md instructions"}]}},
            {type: "response_item", payload: {type: "message", role: "user", content: [{type: "input_text", text: "You are the reviewer.\n\n<!-- fx:agent role=review -->"}]}},
            {type: "turn_context", payload: {model: "gpt-x"}},
            {type: "token_usage_record", timestamp: "2026-01-01T09:00:00.000Z", payload: {usage: {input_tokens: 5000, cached_input_tokens: 4000, cache_write_input_tokens: 0, output_tokens: 500}}}'
    }
    mkdir -p "$HOME/.codex/sessions/2026/01/01"
    codex_session "$wt" >"$HOME/.codex/sessions/2026/01/01/rollout-1.jsonl"
    codex_session "${wt}0" >"$HOME/.codex/sessions/2026/01/01/rollout-2.jsonl"

    mkdir -p "$HOME/.pi/agent/sessions/--x--"
    jq -nc --arg wt "$wt" '{type: "session", id: "p1", cwd: $wt},
        {type: "message", timestamp: "2026-01-01T11:00:00.000Z", message: {role: "user", content: [{type: "text", text: "Carry on."}]}},
        {type: "message", timestamp: "2026-01-01T11:00:01.000Z", message: {role: "assistant", model: "claude-a",
            usage: {input: 10, output: 5, cacheRead: 0, cacheWrite: 0, cost: {total: 0.05}}}}' >"$HOME/.pi/agent/sessions/--x--/a.jsonl"
}

approved_at_ten() {
    jq -n '[["building", "08:00"], ["proposed", "09:30"], ["building", "10:00"], ["building", "12:00"]]
        | map({event: "labeled", label: {name: .[0]}, created_at: "2026-01-01T\(.[1]):00Z"})' >"$FX_STATE/events-12.json"
}

cost_comment() { jq -r '.comments[-1].body' "$FX_STATE/issue-12.json"; }

test_merge_records_the_cost_of_each_stage() {
    ready_to_merge
    sessions "$WT"
    approved_at_ten
    fx merge 12 "feat(reminders): snooze from the notification" "$T/message"
    ok && has "$OUT" "recorded the cost of #12 on the issue"
    local comment
    comment=$(cost_comment)
    has "$comment" '**This issue cost $0.18** at API prices.'
    has "$comment" '| Proposal | Claude Code | claude-a | 11.5k | 100 | $0.05 |'
    has "$comment" '| Build | Claude Code | claude-a | 3.0k | 300 | $0.06 |'
    has "$comment" '| Build | pi | claude-a | 10 | 5 | $0.05 |'
    has "$comment" '| Review | Codex | gpt-x | 5.0k | 500 | $0.02 |'
    has "$comment" '| **Total** | | | **19.5k** | **905** | **$0.18** |'
    local json
    json=$(sed -n 's/.*<!-- fx:cost \(.*\) -->$/\1/p' <<<"$comment")
    is "$(jq -c '.[0]' <<<"$json")" '{"stage":"Proposal","agent":"Claude Code","model":"claude-a","in":11500,"out":100,"usd":0.05}'
    is "$(jq -c 'map(.stage)' <<<"$json")" '["Proposal","Build","Build","Review"]'
}

test_merge_counts_a_change_with_no_proposal_as_build() {
    ready_to_merge
    sessions "$WT"
    rm -r "$HOME/.codex/sessions/2026"
    fx merge 12 "feat(reminders): snooze from the notification" "$T/message"
    ok && lacks "$(cost_comment)" Proposal
    has "$(cost_comment)" '| Build | pi | claude-a | 10 | 5 | $0.05 |'
    has "$(cost_comment)" '| Build | Claude Code | claude-a | 14.5k | 400 | $0.11 |'
}

test_merge_shows_a_model_with_no_price_and_leaves_it_out_of_the_total() {
    ready_to_merge
    sessions "$WT"
    jq 'del(."gpt-x")' "$FX_STATE/prices.json" >"$T/prices" && mv "$T/prices" "$FX_STATE/prices.json"
    fx merge 12 "feat(reminders): snooze from the notification" "$T/message"
    ok && has "$(cost_comment)" '**This issue cost at least $0.16** at API prices.'
    has "$(cost_comment)" '| Review | Codex | gpt-x | 5.0k | 500 | ? |'
    has "$(cost_comment)" '**>$0.16**'
    has "$(cost_comment)" '"model":"gpt-x","in":5000,"out":500,"usd":null}] -->'
}

test_merge_prices_codex_s_guardian_at_nothing() {
    ready_to_merge
    sessions "$WT"
    jq -nc --arg wt "$WT" '{type: "session_meta", payload: {id: "c2", cwd: $wt}},
        {type: "turn_context", payload: {model: "codex-auto-review"}},
        {type: "token_usage_record", timestamp: "2026-01-01T11:00:00.000Z", payload: {usage: {input_tokens: 2000, output_tokens: 100}}}' \
        >"$HOME/.codex/sessions/2026/01/01/rollout-3.jsonl"
    fx merge 12 "feat(reminders): snooze from the notification" "$T/message"
    ok && has "$(cost_comment)" '| Build | Codex | codex-auto-review | 2.0k | 100 | $0.00 |'
    has "$(cost_comment)" '**This issue cost $0.18** at API prices.'
}

test_merge_writes_costs_json_with_the_issue_it_merged() {
    ready_to_merge
    sessions "$WT"
    fx merge 12 "feat(reminders): snooze from the notification" "$T/message"
    ok && is "$(jq -c '.issues[] | [.issue, .merged_at, .total]' "$(costs_json)")" '[12,"2026-01-05T10:00:00Z",0.18]'
    [[ ! -f $FX_STATE/browsed ]] || fail "merge opened the page"
}

test_merge_completes_when_the_cost_files_cannot_be_written() {
    ready_to_merge
    sessions "$WT"
    mkdir -p "$HOME/.fx/${T##*/}__repo" && chmod a-w "$HOME/.fx/${T##*/}__repo"
    fx merge 12 "feat(reminders): snooze from the notification" "$T/message"
    chmod u+w "$HOME/.fx/${T##*/}__repo"
    ok && is "$(jq -r .state "$FX_STATE/pr-7.json")" MERGED
}

test_merge_without_sessions_merges_and_says_no_cost_was_recorded() {
    ready_to_merge
    fx merge 12 "feat(reminders): snooze from the notification" "$T/message"
    ok && has "$OUT" "the cost of #12 was not recorded: no agent kept a record of a session in $WT"
    is "$(jq -r .state "$FX_STATE/pr-7.json")" MERGED
    is "$(jq '.comments | length' "$FX_STATE/issue-12.json")" 0
}

test_issues_shows_the_cost_of_issues_with_a_worktree() {
    issue 12 "Typo" bug "building"
    issue 13 "Not started" bug "ready"
    fx go 12
    sessions "$(worktree_of "$(branch 12)")"
    fx issues
    ok && has "$OUT" " COST "
    has "$(row 12)" ' $0.18 20.4k '
    lacks "$(row 13)" '$'
}

merged() { # merged <number> <title> <closed at> [cost JSON]
    issue "$1" "$2" merged
    jq --arg t "$3" --arg c "${4:-}" '.state = "CLOSED" | .closedAt = $t
        | .comments = (if $c == "" then [] else [{authorAssociation: "OWNER", body: "**This issue cost.**\n\n<sub>fx</sub> <!-- fx:cost \($c) -->"}] end)' \
        "$FX_STATE/issue-$1.json" >"$T/issue" && mv "$T/issue" "$FX_STATE/issue-$1.json"
}
page() { cat "$HOME/.fx/${T##*/}__repo/costs.html"; }
costs_json() { printf '%s' "$HOME/.fx/${T##*/}__repo/costs.json"; }

test_costs_writes_a_page_of_what_each_merged_change_cost() {
    merged 12 "Snooze <b> & more" 2026-01-02T10:00:00Z \
        '[{"stage":"Proposal","agent":"pi","model":"a","in":1,"out":1,"usd":1.004},{"stage":"Build","agent":"pi","model":"<b>","in":1,"out":1,"usd":3},{"stage":"Build","agent":"pi","model":"a","in":1,"out":1,"usd":0.1},{"stage":"Build","agent":"pi","model":"a","in":1,"out":1,"usd":0.016}]'
    merged 13 "Typo" 2026-01-03T10:00:00Z \
        '[{"stage":"Build","agent":"pi","model":"a","in":1,"out":1,"usd":1.5},{"stage":"Review","agent":"Codex","model":"x","in":1,"out":1,"usd":null}]'
    merged 14 "Merged before fx kept costs" 2026-01-01T10:00:00Z
    issue 15 "Open" building
    issue 16 "Closed, not merged" bug
    gh issue close 16
    fx costs
    ok && has "$OUT" "opened $HOME/.fx/${T##*/}__repo/costs.html"
    has "$OUT" "1 merged issue has no cost recorded"
    is "$(cat "$FX_STATE/browsed")" "$HOME/.fx/${T##*/}__repo/costs.html"
    local page
    page=$(page)
    is "$(grep -c '^<tr><td>2026' <<<"$page")" 2
    is "$(grep '^<tr><td>2026' <<<"$page" | head -n 1)" \
        '<tr><td>2026-01-03<td><a href="https://github.com/o/r/issues/13">#13</a> Typo<td><td>$1.50 (a)<td>? (x)<td>&gt;$1.50'
    has "$page" '#12</a> Snooze &lt;b&gt; &amp; more<td>$1.00 (a)<td>$3.12 (&lt;b&gt;, a)<td><td>$4.12'
    has "$page" '<tfoot><tr><td><td>Total<td>$1.00<td>$4.62<td>?<td>&gt;$5.62</tfoot>'
    lacks "$page" '#14'
    is "$(jq -c '.issues[] | [.issue, .title, .merged_at, .proposal, .build, .review, .total, .unpriced]' "$(costs_json)")" \
        '[13,"Typo","2026-01-03T10:00:00Z",0,1.5,0,1.5,true]
[12,"Snooze <b> & more","2026-01-02T10:00:00Z",1,3.12,0,4.12,false]'
    is "$(jq -r '.version, .repository, .fx' "$(costs_json)")" "1
${T##*/}/repo
$(cd "$HERE/../plugin/scripts" && pwd)/fx.sh"
    is "$(git -C "$REPO" status --porcelain)" ""
}

test_costs_records_the_cost_of_a_merged_issue_that_has_none_once() {
    merged 12 "Typo" 2026-01-02T10:00:00Z
    sessions "$HOME/.fx/${T##*/}__repo/worktrees/12"
    approved_at_ten
    fx costs
    ok && has "$OUT" "recorded the cost of #12 on the issue"
    has "$(cost_comment)" '| Proposal | Claude Code | claude-a | 11.5k | 100 | $0.05 |'
    has "$(page)" '#12</a> Typo<td>$0.05 (claude-a)<td>$0.11 (claude-a)<td>$0.02 (gpt-x)<td>$0.18'
    fx costs
    ok && lacks "$OUT" "recorded the cost"
    is "$(jq '.comments | length' "$FX_STATE/issue-12.json")" 1
}

test_costs_ignores_figures_from_a_stranger_or_that_are_not_numbers() {
    merged 12 "Typo" 2026-01-02T10:00:00Z '[{"stage":"Build","agent":"pi","model":"a","in":1,"out":1,"usd":0.5}]'
    merged 13 "Other" 2026-01-03T10:00:00Z '[{"stage":"Build","agent":"pi","model":"a","in":1,"out":1,"usd":"<b>"}]'
    jq '.comments += [{authorAssociation: "NONE", body: "<!-- fx:cost [{\"stage\":\"Build\",\"usd\":999}] -->"}]' \
        "$FX_STATE/issue-12.json" >"$T/issue" && mv "$T/issue" "$FX_STATE/issue-12.json"
    merged 14 "Not entries" 2026-01-04T10:00:00Z '[1,"x"]'
    fx costs
    ok && has "$(page)" '#12</a> Typo<td><td>$0.50 (a)<td><td>$0.50'
    lacks "$(page)" '#13'
    lacks "$(page)" '#14'
}

test_costs_prints_the_page_when_no_browser_opens() {
    merged 12 "Typo" 2026-01-02T10:00:00Z '[{"stage":"Build","agent":"pi","model":"a","in":1,"out":1,"usd":0.5}]'
    FX_NO_BROWSER=1 fx costs
    ok && has "$OUT" "no browser could be opened; the page is at $HOME/.fx/${T##*/}__repo/costs.html"
}

test_costs_live_prints_the_cost_so_far_of_each_issue_with_a_worktree() {
    issue 12 "Typo" bug "building"
    issue 13 "Not started yet" bug "building"
    fx go 12
    fx go 13
    sessions "$(worktree_of "$(branch 12)")"
    fx costs --live
    ok && is "$(jq -c '.[] | [.issue, .usd, .tokens, .unpriced]' <<<"$OUT")" '[12,0.18,20415,false]'
    [[ ! -f $FX_STATE/browsed ]] || fail "--live opened the page"
}

fetches() { grep -c '^gh api repos/BerriAI/litellm' "$FX_STATE/gh.log"; }

test_prices_are_fetched_once_a_day_and_kept_when_a_fetch_fails() {
    issue 12 "Typo" bug "building"
    fx go 12
    sessions "$(worktree_of "$(branch 12)")"
    fx issues
    has "$(row 12)" ' $0.18 '
    rm "$FX_STATE/prices.json"
    fx issues
    has "$(row 12)" ' $0.18 ' && is "$(fetches)" 1
    touch -t 202001010000 "$HOME/.fx/prices.json"
    fx issues
    has "$(row 12)" ' $0.18 ' && is "$(fetches)" 2
    rm "$HOME/.fx/prices.json"
    fx issues
    ok && has "$(row 12)" ' >$0.05 20.4k '
}

test_first_prompts_end_with_the_agents_role() {
    issue 12 "Typo" bug "building"
    fx go 12
    is "$(tail -n 1 "$(prompt_file 12 fx-prompt.md)")" "<!-- fx:agent role=change -->"
    pr 7 "$(branch 12)"
    fx review 12
    ok && is "$(tail -n 1 "$(prompt_file 12 fx-review-prompt.md)")" "<!-- fx:agent role=review -->"
}

## herdr

HERDR=$HERE/../plugin/herdr
herdr_home() { export HERDR_APP_HOME=$T/herdr-app; mkdir -p "$HERDR_APP_HOME"; }
installed() { printf '%s' "$HERDR_APP_HOME/layouts/fx.json"; }
hide_cards() { # what the mod does as agents come and go
    jq '(.. | objects | select(.id? == "fx-cost-card" or .id? == "fx-right")) |= (.hidden = true | .size = {px: 99})' "$(installed)" >"$T/l" && mv "$T/l" "$(installed)"
}

test_herdr_installs_the_mod_layout_and_keys() {
    herdr_home
    printf '{"global": {"cmd-q": "app.quit"}, "terminal": {"cmd-c": "terminal.copy"}, "layout:fx": {"x": "y"}}\n' >"$HERDR_APP_HOME/keys.json"
    fx herdr install
    ok && has "$OUT" "installed fx's herdr layout"
    cmp "$HERDR/mods/fx-stack/main.js" "$HERDR_APP_HOME/mods/fx-stack/main.js" && is "$(jq -S 'del(.. | .fx?)' "$(installed)")" "$(jq -S . "$HERDR/layouts/fx.json")"
    [[ ! -L $HERDR_APP_HOME/mods/fx-stack/main.js ]]
    is "$(jq -c 'del(.["layout:fx"])' "$HERDR_APP_HOME/keys.json")" '{"global":{"cmd-q":"app.quit"},"terminal":{"cmd-c":"terminal.copy"}}'
    is "$(jq -c '.["layout:fx"]' "$HERDR_APP_HOME/keys.json")" "$(jq -c '.["layout:fx"]' "$HERDR/keys.json")"
    is "$(cat "$FX_STATE/herdr-checks")" "$(native "$HERDR_APP_HOME/mods/fx-stack")"
}

test_herdr_again_changes_nothing_even_after_the_mod_rewrote_the_layout() {
    herdr_home
    fx herdr install
    hide_cards
    sleep 1
    touch "$T/mark"
    fx herdr install
    ok && is "$(find "$HERDR_APP_HOME" -type f -newer "$T/mark")" ""
}

test_herdr_upgrades_a_layout_the_person_left_alone() {
    herdr_home
    fx herdr install
    hide_cards
    jq '.title = "old"' "$HOME/.fx/herdr/fx.json" >"$T/l" && mv "$T/l" "$HOME/.fx/herdr/fx.json"
    jq '.title = "old"' "$(installed)" >"$T/l" && mv "$T/l" "$(installed)"
    fx herdr install
    ok && is "$(jq -r .title "$(installed)")" fx
}

test_herdr_asks_before_replacing_a_layout_the_person_edited() {
    herdr_home
    mkdir -p "$HERDR_APP_HOME/layouts"
    jq '.title = "mine"' "$HERDR/layouts/fx.json" >"$(installed)"
    fx herdr install
    is "$STATUS" 3 && has "$OUT" "fx herdr install --replace"
    is "$(jq -r .title "$(installed)")" mine
    [[ ! -e $HERDR_APP_HOME/mods ]]
    fx herdr install --replace
    ok && is "$(jq -r .title "$(installed)")" fx
}

test_herdr_points_the_mod_at_fx_home() {
    herdr_home
    FX_HOME=$T/fx fx herdr install
    ok && is "$(jq -r '[.. | objects | select(.id? == "fx-top" or .id? == "fx-stack-sync") | .content.props.fx_home] | unique | join(" ")' "$(installed)")" "$(native "$T/fx")"
}

test_herdr_points_the_mod_at_this_fx() {
    herdr_home
    fx herdr install
    ok && is "$(jq -r '[.. | objects | select(.id? == "fx-top" or .id? == "fx-stack-sync") | .content.props.fx] | unique | join(" ")' "$(installed)")" "$(native "$(cd "$(dirname "$FX")" && pwd)/fx.sh")"
    is "$(jq -r '.. | objects | select(.id? == "fx-top") | .content.props.fx_home // "unset"' "$(installed)")" unset
}

test_herdr_without_install_prints_the_usage() {
    herdr_home
    fx herdr
    refused "usage"
    fx herdr --replace
    refused "usage"
    [[ ! -e $HERDR_APP_HOME/layouts ]]
}

test_herdr_refuses_an_old_herdr_app() {
    herdr_home
    FX_HERDR_VERSION=0.1.9 fx herdr install
    refused "needs herdr-app 0.1.21 or later, and this is 0.1.9"
    [[ ! -e $HERDR_APP_HOME/layouts ]]
}

test_check_says_whether_the_herdr_layout_is_installed_and_current() {
    herdr_home
    fx check
    has "$OUT" "herdr layout: not installed; run fx:herdr"
    fx herdr install
    fx check
    has "$OUT" "herdr layout: ok"
    echo "// older" >>"$HERDR_APP_HOME/mods/fx-stack/main.js"
    fx check
    has "$OUT" "herdr layout: differs from this fx; run fx:herdr to upgrade it"
}

test_herdr_shipped_mod_passes_herdr_app_check() {
    local real
    real=$(PATH=$ORIGINAL_PATH command -v herdr-app) || { printf '    skipped: herdr-app is not installed\n' >&2; return 0; }
    "$real" check "$HERDR/mods/fx-stack"
}

# shellcheck source-path=SCRIPTDIR source=stage-agents.sh
source "$HERE/stage-agents.sh"

## run

ORIGINAL_PATH=$PATH
passed=0 failed=0
for test in $(declare -F | awk '{print $3}' | grep '^test_' | grep -- "${1:-}"); do
    # Not run as an if condition, where bash would ignore set -e.
    (set -e; setup; cd "$T"; "$test")
    if (($? == 0)); then
        printf 'ok    %s\n' "$test"
        passed=$((passed + 1))
    else
        printf 'FAIL  %s\n' "$test"
        failed=$((failed + 1))
    fi
done
printf '\n%s passed, %s failed\n' "$passed" "$failed"
((failed == 0))
