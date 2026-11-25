#!/usr/bin/env bash
# The steps behind /fx:go, /fx:drop and /fx:triage that are the same every time.
# Needs git, gh and, for go and drop, herdr-core's hc. Runs in Git Bash on Windows.
set -euo pipefail

die() {
    printf 'fx: %s\n' "$*" >&2
    exit 1
}

usage() {
    die "usage: fx.sh go <issue> | drop <issue> | label <issue> <stage|none> [kind label]"
}

STAGES=("needs info" parent ready queued proposing proposed building "ready to merge" failed merged)
KINDS=(bug enhancement performance documentation chore question)

root=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)") ||
    die "run this inside a git repository"

repo_name() {
    local url
    url=$(git -C "$root" remote get-url origin) ||
        die "this repository has no origin; fx needs one on GitHub"
    url=${url%/}
    url=${url%.git}
    REPO_NAME=${url##*[/:]}
    url=${url%[/:]*}
    REPO_OWNER=${url##*[/:]}
}

worktree() {
    repo_name
    printf '%s/%s__%s/worktrees/%s' "${FACTORY_HOME:-$HOME/.factory}" "$REPO_OWNER" "$REPO_NAME" "$1"
}

# hc names are global to the machine, so the repository's name keeps two projects' #12 apart.
terminal() {
    repo_name
    local name
    name=$(printf '%s' "$REPO_NAME" | tr '[:upper:]' '[:lower:]' | tr -c 'a-z0-9' '-' | cut -c1-24)
    printf '%s-%s' "$name" "$1"
}

branch_of() {
    git -C "$root" branch --list "fx/$1-*" --format='%(refname:short)' | head -n 1
}

worktree_of() {
    git -C "$root" worktree list --porcelain |
        awk -v want="branch refs/heads/$1" '/^worktree /{path=substr($0, 10)} $0 == want {print path; exit}'
}

slug() {
    printf '%s' "$1" | tr '[:upper:]' '[:lower:]' | tr -cs 'a-z0-9' '\n' | sed '/^$/d' | head -n 5 | paste -sd- -
}

# hc on Windows wants C:/Users/..., not Git Bash's /c/Users/...
native() {
    if command -v cygpath >/dev/null; then cygpath -m "$1"; else printf '%s' "$1"; fi
}

contains() {
    local want=$1 item
    shift
    for item in "$@"; do [[ $item == "$want" ]] && return 0; done
    return 1
}

need_hc() {
    command -v hc >/dev/null || die "hc is not installed; install herdr-core from https://herdr.dev/core/"
}

label() {
    local n=$1 stage=$2 kind=${3:-} l
    if [[ $stage != none ]]; then
        contains "$stage" "${STAGES[@]}" || die "unknown stage '$stage'; one of: ${STAGES[*]}, none"
        stage="fx: $stage"
    fi
    [[ -z $kind ]] || contains "$kind" "${KINDS[@]}" || die "unknown kind label '$kind'; one of: ${KINDS[*]}"
    local args=()
    while IFS= read -r l; do
        if [[ $l == "fx: "* && $l != "$stage" ]]; then
            args+=(--remove-label "$l")
        elif [[ -n $kind && $l != "$kind" ]] && contains "$l" "${KINDS[@]}"; then
            args+=(--remove-label "$l")
        fi
    done < <(gh issue view "$n" --json labels --jq '.labels[].name')
    [[ $stage == none ]] || args+=(--add-label "$stage")
    [[ -z $kind ]] || args+=(--add-label "$kind")
    ((${#args[@]} == 0)) || gh issue edit "$n" "${args[@]}" >/dev/null ||
        die "could not set #$n's labels; if one is missing from the repository, run \`fx init\`"
}

prompt() {
    local n=$1 branch=$2 base=$3 issue
    issue=$(gh issue view "$n" --json number,title,body,comments --jq \
        '"#\(.number): \(.title)\n\n\(.body)\n" + ([.comments[] | "\n--- @\(.author.login) commented:\n\(.body)\n"] | join(""))')
    cat <<EOF
You are working on GitHub issue #$n in this worktree, on the branch \`$branch\`, made from \`$base\`. Other issues are being worked on in other worktrees; touch nothing outside this one.

Follow AGENTS.md. If the change needs an OpenSpec proposal, write it first, then stop and show it to me; build only once I approve it. If the worktree already has commits, read \`git log $base..HEAD\` and \`git status\` first and carry on from there.

Commit as you go with Conventional Commits. When the work is done and the project's checks pass, push the branch, open a draft pull request with \`gh pr create --draft\` whose body ends with \`Fixes #$n\`, then stop and tell me what you did. Never merge.

The issue:

$issue
EOF
}

go() {
    local n=$1 meta state title labels
    meta=$(gh issue view "$n" --json state,title,labels --jq '[.state, .title, ([.labels[].name] | join(","))] | join("\t")') ||
        die "could not read #$n from GitHub"
    IFS=$'\t' read -r state title labels <<<"$meta"
    [[ $state == OPEN ]] || die "#$n is closed"
    case ",$labels," in
    *",fx: parent,"*) die "#$n is a parent; start one of its sub-issues instead" ;;
    *",fx: needs info,"*) die "#$n needs information first; answer its questions on the issue, then run /fx:triage $n" ;;
    esac

    need_hc
    local space=${FX_HERDR_SPACE:-$(git -C "$root" config --get fx.herdrSpace || true)}
    if [[ -z $space ]]; then
        printf 'fx: no herdr space is set for this repository; set it with `git config fx.herdrSpace <space id>`\n' >&2
        exit 3
    fi

    local term
    term=$(terminal "$n")
    if hc get "$term" >/dev/null 2>&1; then
        # rm removes only a finished terminal, so a failure means the agent is still there.
        if ! hc rm "$term" >/dev/null 2>&1; then
            printf '#%s is already running in herdr as %s\n' "$n" "$term"
            return
        fi
    fi

    local wt branch base
    base=$(git -C "$root" rev-parse --abbrev-ref HEAD)
    [[ $base != HEAD ]] || die "your checkout is not on a branch; check one out to build changes from"
    branch=$(branch_of "$n")
    wt=${branch:+$(worktree_of "$branch")}
    if [[ -z $wt ]]; then
        wt=$(worktree "$n")
        mkdir -p "$(dirname "$wt")"
        if [[ -n $branch ]]; then
            git -C "$root" worktree add -q "$wt" "$branch"
        else
            branch="fx/$n-$(slug "$title")"
            git -C "$root" worktree add -q -b "$branch" "$wt" "$base"
        fi
    fi

    local tab
    tab=tb$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')
    # --no-parent: the agent must outlive the session that ran /fx:go.
    hc run --bg --keep --no-parent --name "$term" --cwd "$(native "$wt")" \
        --label "herdr.space=$space" --label "herdr.tab=$tab" --label "fx.issue=$n" \
        -- claude -n "fx #$n: $title" "$(prompt "$n" "$branch" "$base")" >/dev/null
    label "$n" building

    printf '#%s started in a new herdr tab\n  terminal: %s\n  branch:   %s\n  worktree: %s\n' "$n" "$term" "$branch" "$wt"
}

drop() {
    local n=$1 wt branch term found=
    branch=$(branch_of "$n")
    wt=${branch:+$(worktree_of "$branch")}
    term=$(terminal "$n")
    if command -v hc >/dev/null && hc get "$term" >/dev/null 2>&1; then
        hc kill "$term" >/dev/null 2>&1 || true
        for _ in 1 2 3 4 5; do
            hc rm "$term" >/dev/null 2>&1 && break
            sleep 1
        done
        printf 'stopped %s\n' "$term"
        found=1
    fi
    if [[ -n $branch ]]; then
        local pr
        for pr in $(gh pr list --head "$branch" --state open --json number --jq '.[].number'); do
            gh pr close "$pr" >/dev/null
            printf 'closed pull request #%s\n' "$pr"
        done
        if git -C "$root" ls-remote --exit-code --heads origin "$branch" >/dev/null 2>&1; then
            git -C "$root" push -q origin --delete "$branch"
            printf 'deleted %s on origin\n' "$branch"
        fi
    fi
    if [[ -n $wt ]]; then
        git -C "$root" worktree remove --force "$wt"
        printf 'removed %s\n' "$wt"
        found=1
    fi
    if [[ -n $branch ]]; then
        git -C "$root" branch -q -D "$branch"
        printf 'deleted %s\n' "$branch"
        found=1
    fi
    [[ -n $found ]] || die "#$n has no change to drop"
    label "$n" none
    printf 'dropped #%s\n' "$n"
}

case "${1:-}" in
go | drop)
    [[ ${2:-} =~ ^[0-9]+$ && $# -eq 2 ]] || usage
    "$1" "$2"
    ;;
label)
    [[ ${2:-} =~ ^[0-9]+$ && $# -ge 3 && $# -le 4 ]] || usage
    label "$2" "$3" "${4:-}"
    ;;
*) usage ;;
esac
