#!/usr/bin/env bash
# The steps of the fx plugin's skills that are the same every time.
# Needs git, gh and, for go, drop and issues, herdr-core's hc. issues reads hc's JSON with jq.
# Runs in Git Bash on Windows.
set -euo pipefail

die() {
    printf 'fx: %s\n' "$*" >&2
    exit 1
}

usage() {
    die "usage: fx.sh init | check | issues | go <issue> [--agent <name>] | drop [issue] | open-issue [issue] | label <issue> <stage|none> [kind label]"
}

STAGES=("needs info" parent ready queued proposing proposed building "ready to merge" failed merged)
KINDS=(bug enhancement performance documentation chore question)

find_root() {
    root=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)") &&
        [[ $root != . ]] || die "run this inside a git repository"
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
    name="fx #$n"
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

# The issue whose worktree this is, from its fx/<issue>-… branch.
current_issue() {
    local branch
    branch=$(git branch --show-current 2>/dev/null) || return 1
    [[ $branch =~ ^fx/([0-9]+)- ]] || return 1
    printf '%s' "${BASH_REMATCH[1]}"
}

drop() {
    local n=$1 wt branch term inside= running=
    branch=$(branch_of "$n")
    wt=${branch:+$(worktree_of "$branch")}
    term=$(terminal "$n")
    if [[ -n $wt ]]; then
        case "$(pwd -P)/" in "$(cd "$wt" && pwd -P)/"*) inside=1 ;; esac
    fi
    if command -v hc >/dev/null && hc get "$term" >/dev/null 2>&1; then
        running=1
    fi
    [[ -n $branch || -n $running ]] || die "#$n has no change to drop"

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
    label "$n" none

    # Stops the agent, then removes its worktree and branch. Windows won't remove a folder a running
    # program is in, so the agent goes first.
    local rest='cd "$1"
        if [ -n "$2" ]; then
            hc kill "$2" >/dev/null 2>&1
            for _ in 1 2 3 4 5; do sleep 1; hc rm "$2" >/dev/null 2>&1 && break; done
        fi
        if [ -n "$3" ]; then
            for _ in 1 2 3 4 5; do git worktree remove --force "$3" 2>/dev/null && break; sleep 1; done
        fi
        if [ -n "$4" ]; then git branch -q -D "$4"; fi'
    local args=("$root" "${running:+$term}" "$wt" "$branch")
    if [[ -n $inside ]]; then
        # Stopping the agent this runs under ends this session, so the rest carries on apart from it.
        printf 'dropped #%s; stopping %s, which ends this session, then removing %s and %s\n' "$n" "$term" "$wt" "$branch"
        cd "$root"
        if command -v setsid >/dev/null; then
            setsid nohup bash -c "$rest" _ "${args[@]}" >/dev/null 2>&1 &
        else
            nohup bash -c "$rest" _ "${args[@]}" >/dev/null 2>&1 &
        fi
        disown
        return
    fi
    bash -c "$rest" _ "${args[@]}"
    [[ -z $running ]] || printf 'stopped %s\n' "$term"
    [[ -z $wt ]] || printf 'removed %s\n' "$wt"
    [[ -z $branch ]] || printf 'deleted %s\n' "$branch"
    printf 'dropped #%s\n' "$n"
}

open_issue() {
    local n=$1 url
    url=$(gh issue view "$n" --json url --jq .url) || die "could not find #$n on GitHub"
    if gh issue view "$n" --web >/dev/null 2>&1; then
        printf 'opened %s\n' "$url"
    else
        printf 'no browser could be opened; the issue is at %s\n' "$url"
    fi
}

# What fx needs from each agent, as `<skill> <where it comes from>`. plugin/README.md in
# galpin/factory says why each is needed and how to install it.
REQUIRED=(
    "create-verification-skill pstack"
    "no-comments pstack"
    "unslop pstack"
    "ponytail-review ponytail"
    "openspec-propose OpenSpec"
    "openspec-apply-change OpenSpec"
    "openspec-verify-change OpenSpec"
)

# Folders holding <skill>/SKILL.md, then folders whose plugins hold skills further down.
skill_dirs() {
    case "$1" in
    claude) printf '%s\n' "$root/.claude/skills" "$HOME/.claude/skills" ;;
    codex) printf '%s\n' "$root/.agents/skills" "$HOME/.agents/skills" /etc/codex/skills ;;
    esac
}

plugin_dirs() {
    case "$1" in
    claude) printf '%s\n' "$HOME/.claude/plugins" ;;
    codex) printf '%s\n' "$HOME/.codex" ;;
    esac
}

sees_skill() {
    local agent=$1 name=$2 dir
    while IFS= read -r dir; do
        [[ -f $dir/$name/SKILL.md ]] && return 0
    done < <(skill_dirs "$agent")
    while IFS= read -r dir; do
        [[ -d $dir ]] && [[ -n $(find "$dir" -maxdepth 9 -path "*/skills/$name/SKILL.md" -print -quit 2>/dev/null) ]] &&
            return 0
    done < <(plugin_dirs "$agent")
    return 1
}

check() {
    local agents=() agent entry name from row missing=
    for agent in claude codex; do
        command -v "$agent" >/dev/null && agents+=("$agent")
    done
    if ((${#agents[@]} == 0)); then
        agents=(claude codex)
        printf 'neither claude nor codex is on PATH, so both are shown\n\n'
    fi

    printf '%-28s %-10s' SKILL FROM
    printf ' %-9s' "${agents[@]}"
    printf '\n'
    for entry in "${REQUIRED[@]}"; do
        read -r name from <<<"$entry"
        row=$(printf '%-28s %-10s' "$name" "$from")
        for agent in "${agents[@]}"; do
            if sees_skill "$agent" "$name"; then
                row+=$(printf ' %-9s' ok)
            else
                row+=$(printf ' %-9s' missing)
                missing=1
            fi
        done
        printf '%s\n' "$row"
    done

    local verify=() dir
    for dir in "$root"/.agents/skills/verify* "$root"/.claude/skills/verify* "$root"/.cursor/skills/verify*; do
        [[ -f $dir/SKILL.md ]] && verify+=("${dir#"$root"/}")
    done
    printf '\nverify skill: '
    if ((${#verify[@]} == 0)); then
        printf 'none yet; ask your agent to run create-verification-skill\n'
    else
        printf '%s\n' "${verify[*]}"
        [[ ${verify[*]} == *.claude/skills/* ]] || printf '  Claude Code reads only .claude/skills; copy it there too\n'
        [[ ${verify[*]} == *.agents/skills/* ]] || printf '  Codex reads only .agents/skills; copy it there too\n'
    fi

    printf '\ntools:\n'
    local tool
    for tool in git gh hc jq openspec; do
        if ! command -v "$tool" >/dev/null; then
            case "$tool" in
            jq) printf '  %-9s missing: issues shows no agent states without it\n' "$tool" ;;
            *) printf '  %-9s missing\n' "$tool"; missing=1 ;;
            esac
        elif [[ $tool == gh ]] && ! gh auth status >/dev/null 2>&1; then
            printf '  %-9s not signed in: run `gh auth login`\n' gh
            missing=1
        else
            printf '  %-9s ok\n' "$tool"
        fi
    done
    [[ -z $missing ]]
}

# Creates the labels fx uses that the repository lacks, matching names in any case.
init() {
    local have wanted entry name colour created=()
    have=$(gh label list --limit 1000 --json name --jq '.[].name' | tr '[:upper:]' '[:lower:]') ||
        die "could not read this repository's labels from GitHub"
    wanted=(
        "fx: needs info=d93f0b" "fx: parent=5319e7" "fx: ready=0e8a16" "fx: queued=c5def5"
        "fx: proposing=bfd4f2" "fx: proposed=fef2c0" "fx: building=1d76db" "fx: ready to merge=0e8a16"
        "fx: failed=b60205" "fx: merged=6f42c1" "fx: needs you=e99695"
    )
    for name in "${KINDS[@]}"; do wanted+=("$name=ededed"); done
    for entry in "${wanted[@]}"; do
        name=${entry%=*}
        colour=${entry##*=}
        if ! grep -qxF "$(printf '%s' "$name" | tr '[:upper:]' '[:lower:]')" <<<"$have"; then
            gh label create "$name" --color "$colour" >/dev/null || die "could not create the label '$name'"
            created+=("$name")
        fi
    done
    if ((${#created[@]})); then
        printf 'created labels: %s\n' "$(IFS=,; printf '%s' "${created[*]}" | sed 's/,/, /g')"
    else
        printf 'labels: all there\n'
    fi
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
    exited) echo "fx:go $n to restart its agent" ;;
    *)
        case "$stage" in
        "needs info") echo "needs you: answer on the issue, then fx:triage $n" ;;
        parent) echo "break it into sub-issues" ;;
        ready | queued) echo "fx:go $n" ;;
        "ready to merge") echo "needs you: merge its pull request" ;;
        merged) echo "close it" ;;
        "") if [[ $triaged == 1 ]]; then echo ""; else echo "fx:triage $n"; fi ;;
        *)
            if [[ $needs_you == 1 ]]; then
                echo "needs you"
            elif [[ -n $agent || -z $AGENTS_KNOWN ]]; then
                echo ""
            else
                echo "fx:go $n to start its agent again"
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
init)
    [[ $# -eq 1 ]] || usage
    find_root
    init
    ;;
check)
    [[ $# -eq 1 ]] || usage
    find_root
    check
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
drop | open-issue)
    if [[ $# -eq 1 ]]; then
        n=$(current_issue) || die "name the issue, or run $1 inside an issue's worktree"
    else
        [[ ${2:-} =~ ^[0-9]+$ && $# -eq 2 ]] || usage
        n=$2
    fi
    find_root
    if [[ $1 == drop ]]; then drop "$n"; else open_issue "$n"; fi
    ;;
label)
    [[ ${2:-} =~ ^[0-9]+$ && $# -ge 3 && $# -le 4 ]] || usage
    find_root
    label "$2" "$3" "${4:-}"
    ;;
*) usage ;;
esac
