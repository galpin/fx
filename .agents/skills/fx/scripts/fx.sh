#!/usr/bin/env bash
# The steps of the fx skill that are the same every time.
# Needs git, gh and, for go, drop and issues, herdr-core's hc. issues reads hc's JSON with jq.
# Runs in Git Bash on Windows.
set -euo pipefail

die() {
    printf 'fx: %s\n' "$*" >&2
    exit 1
}

usage() {
    die "usage: fx.sh issues | go <issue> [--agent <name>] | drop <issue> | label <issue> <stage|none> [kind label] | link"
}

STAGES=("needs info" parent ready queued proposing proposed building "ready to merge" failed merged)
KINDS=(bug enhancement performance documentation chore question)

find_root() {
    root=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)") &&
        [[ $root != . ]] || die "run this inside a git repository"
}

# Claude Code reads skills only from .claude/skills, so this links the skill there from its
# .agents/skills folder, in a project or in your home directory. A link committed to git would
# check out as a plain file on Windows, so each machine makes its own: a junction on Windows,
# which needs no admin rights, else a symlink.
link() {
    local skill agents link
    skill=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
    agents=$(dirname "$(dirname "$skill")")
    [[ $(basename "$agents") == .agents ]] || die "the fx skill must be in a .agents/skills folder to link it; it is in $skill"
    link="$(dirname "$agents")/.claude/skills/fx"
    if [[ -L $link || -d $link ]] && [[ $(cd "$link" && pwd -P) == $(cd "$skill" && pwd -P) ]]; then
        printf '%s already links to %s\n' "$link" "$skill"
        return
    fi
    [[ ! -e $link ]] || die "$link already exists and is not a link to $skill; move it away first"
    mkdir -p "$(dirname "$link")"
    case "$(uname -s)" in
    MINGW* | MSYS* | CYGWIN*) cmd //c mklink /J "$(cygpath -w "$link")" "$(cygpath -w "$skill")" >/dev/null ;;
    *) ln -s "../../.agents/skills/fx" "$link" ;;
    esac
    printf 'linked %s to %s\n' "$link" "$skill"
}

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

# The command that starts an agent, as words with {name} and {prompt} standing for the tab's name
# and the first prompt. Each stays one argument whatever it holds; a template has no quoting.
# `git config fx.agents.<agent> '<command>'` adds an agent or replaces a built-in one.
launch_template() {
    local agent=$1 template
    template=$(git -C "$root" config --get "fx.agents.$agent" || true)
    if [[ -z $template ]]; then
        case "$agent" in
        claude) template='claude -n {name} {prompt}' ;;
        codex) template='codex {prompt}' ;;
        opencode) template='opencode --prompt {prompt}' ;;
        *) die "no command is set for starting '$agent'; set one with: git config fx.agents.$agent '<command> {prompt}'" ;;
        esac
    fi
    [[ $template == *"{prompt}"* ]] ||
        die "the command for '$agent' has no {prompt}, so the issue can't reach it; fix it with: git config fx.agents.$agent '<command> {prompt}'"
    printf '%s' "$template"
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
    local n=$1 agent=${2:-} meta state title labels
    agent=${agent:-$(git -C "$root" config --get fx.agent || echo claude)}
    local template words
    template=$(launch_template "$agent")
    read -ra words <<<"$template"
    command -v "${words[0]}" >/dev/null || die "'${words[0]}', the command that starts $agent, is not installed or not on PATH"
    meta=$(gh issue view "$n" --json state,title,labels --jq '[.state, .title, ([.labels[].name] | join(","))] | join("\t")') ||
        die "could not read #$n from GitHub"
    IFS=$'\t' read -r state title labels <<<"$meta"
    [[ $state == OPEN ]] || die "#$n is closed"
    case ",$labels," in
    *",fx: parent,"*) die "#$n is a parent; start one of its sub-issues instead" ;;
    *",fx: needs info,"*) die "#$n needs information first; answer its questions on the issue, then triage it again" ;;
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

    local tab name text word argv=()
    tab=tb$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')
    name="fx #$n: $title"
    text=$(prompt "$n" "$branch" "$base")
    for word in "${words[@]}"; do
        word=${word//"{name}"/"$name"}
        argv+=("${word//"{prompt}"/"$text"}")
    done
    # --no-parent: the agent must outlive the session that started it.
    hc run --bg --keep --no-parent --name "$term" --cwd "$(native "$wt")" \
        --label "herdr.space=$space" --label "herdr.tab=$tab" --label "fx.issue=$n" --label "fx.agent=$agent" \
        -- "${argv[@]}" >/dev/null
    label "$n" building

    printf '#%s started in a new herdr tab\n  agent:    %s\n  terminal: %s\n  branch:   %s\n  worktree: %s\n' "$n" "$agent" "$term" "$branch" "$wt"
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

# Each of this repository's agents as `<issue> TAB <state>`: blocked, working, done, idle, exited,
# or empty when hc knows no status for it.
agents() {
    local prefix
    prefix="$(terminal "")"
    hc ls --all --json 2>/dev/null | jq -r --arg prefix "$prefix" '
        (.terminals // .)[]
        | select((.name // "") | startswith($prefix))
        | (.name | ltrimstr($prefix)) as $n
        | select($n | test("^[0-9]+$"))
        | (.status | if type == "object" then (.state // .status // "") elif type == "string" then . else "" end) as $status
        | (if (.state // "") | test("finished|exited|dead"; "i") then "exited" else $status end) as $agent
        | "\($n)\t\($agent)"'
}

next_step() {
    local n=$1 stage=$2 agent=$3 needs_you=$4 triaged=$5
    case "$agent" in
    blocked) echo "needs you: answer in its tab" ;;
    done | idle) echo "needs you: see its tab" ;;
    working) echo "" ;;
    exited) echo "go $n to restart its agent" ;;
    *)
        case "$stage" in
        "needs info") echo "needs you: answer on the issue, then triage $n" ;;
        parent) echo "break it into sub-issues" ;;
        ready | queued) echo "go $n" ;;
        "ready to merge") echo "needs you: merge its pull request" ;;
        merged) echo "close it" ;;
        "") if [[ $triaged == 1 ]]; then echo ""; else echo "triage $n"; fi ;;
        *)
            if [[ $needs_you == 1 ]]; then
                echo "needs you"
            elif [[ -n $agent || -z $AGENTS_KNOWN ]]; then
                echo ""
            else
                echo "go $n to start its agent again"
            fi
            ;;
        esac
        ;;
    esac
}

issues() {
    local -A agent=()
    local n state
    AGENTS_KNOWN=
    if command -v hc >/dev/null && command -v jq >/dev/null; then
        AGENTS_KNOWN=1
        while IFS=$'\t' read -r n state; do
            agent[$n]=${state:--}
        done < <(agents)
    fi

    local rows
    rows=$(gh issue list --state open --limit 200 --json number,title,body,labels --jq '
        def kinds: ["bug", "enhancement", "performance", "documentation", "chore", "question"];
        .[]
        | [.labels[].name] as $labels
        | ([$labels[] | select(. as $l | kinds | index($l))] | first // "") as $kind
        | ([$labels[] | select(startswith("fx: ") and . != "fx: needs you") | ltrimstr("fx: ")] | first // "") as $stage
        | (if ($labels | index("fx: needs you")) then 1 else 0 end) as $needs_you
        | (if $stage != "" or (.body // "" | startswith("<!-- fx:issue v1 ")) or ($labels | index("duplicate")) or ($labels | index("wontfix")) then 1 else 0 end) as $triaged
        | [.number, $kind, $stage, $needs_you, $triaged, .title] | map(tostring) | join("\u001f")') ||
        die "could not list issues from GitHub"

    printf '%-6s %-13s %-15s %-8s %-42s %s\n' "#" KIND STAGE AGENT TITLE NEXT
    local kind stage needs_you triaged title a
    # A tab is whitespace to read, so empty fields would collapse; the unit separator isn't.
    while IFS=$'\x1f' read -r n kind stage needs_you triaged title; do
        [[ -n $n ]] || continue
        a=${agent[$n]:-}
        [[ $a == - ]] && a="running"
        ((${#title} <= 40)) || title="${title:0:37}..."
        printf '%-6s %-13s %-15s %-8s %-42s %s\n' "$n" "$kind" "$stage" "$a" "$title" \
            "$(next_step "$n" "$stage" "$a" "$needs_you" "$triaged")"
    done <<<"$rows"

    if ! command -v hc >/dev/null; then
        printf '\nhc is not installed, so agents are not shown\n'
    elif ! command -v jq >/dev/null; then
        printf '\njq is not installed, so agents are not shown; install it, e.g. `winget install jqlang.jq` on Windows\n'
    elif ((${#agent[@]})); then
        printf '\nagents are hc terminals named %s<issue>\n' "$(terminal "")"
    fi
}

case "${1:-}" in
link)
    [[ $# -eq 1 ]] || usage
    link
    ;;
issues)
    [[ $# -eq 1 ]] || usage
    find_root
    issues
    ;;
go)
    [[ ${2:-} =~ ^[0-9]+$ ]] || usage
    if [[ $# -eq 4 && $3 == --agent && $4 =~ ^[a-z0-9-]+$ ]]; then
        agent=$4
    elif [[ $# -eq 2 ]]; then
        agent=
    else
        usage
    fi
    find_root
    go "$2" "$agent"
    ;;
drop)
    [[ ${2:-} =~ ^[0-9]+$ && $# -eq 2 ]] || usage
    find_root
    drop "$2"
    ;;
label)
    [[ ${2:-} =~ ^[0-9]+$ && $# -ge 3 && $# -le 4 ]] || usage
    find_root
    label "$2" "$3" "${4:-}"
    ;;
*) usage ;;
esac
