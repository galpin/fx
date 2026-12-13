#!/usr/bin/env bash
# The steps of the fx plugin's skills that are the same every time.
# Needs git, gh and, for go, drop and issues, herdr-core's hc. issues reads hc's JSON with jq,
# which an issue's cost needs too.
# Runs in Git Bash on Windows.
set -euo pipefail

die() {
    printf 'fx: %s\n' "$*" >&2
    exit 1
}

usage() {
    die "usage: fx.sh init | check | issues | go <issue> [--agent <name>] [--yolo] | review <issue> [--agent <name>] | reviewed <issue> <clean|findings> <file> | merge [issue] <subject> <body file> [--skip-checks] | close <issue> | drop [issue] | open [issue] | stage <issue> <stage> [needs-you] | label <issue> <stage|none> [kind label]"
}

SELF="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/$(basename "${BASH_SOURCE[0]}")"
PLUGIN=$(dirname "$(dirname "$SELF")")
STAGES=("needs info" parent ready queued proposing proposed building "ready to merge" failed merged)
KINDS=(bug enhancement performance documentation chore question)
ROLE_MARKER='<!-- fx:agent role=%s -->'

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
    printf '%s/%s__%s/worktrees/%s' "${FX_HOME:-$HOME/.fx}" "$REPO_OWNER" "$REPO_NAME" "$1"
}

# The name an agent's terminal shows in herdr. hc names are global to the machine, so fx finds
# agents by label, with agent_of. A name is at most 32 characters, which leaves room for -rv.
terminal() {
    repo_name
    local name
    name=$(printf '%s' "$REPO_NAME" | tr '[:upper:]' '[:lower:]' | tr -c 'a-z0-9' '-' | cut -c1-22)
    printf '%s-%s' "$name" "$1"
}

review_terminal() {
    printf '%s-rv' "$(terminal "$1")"
}

repo_label() {
    repo_name
    printf '%s/%s' "$REPO_OWNER" "$REPO_NAME" | tr '[:upper:]' '[:lower:]'
}

address() {
    grep -o '"address":"[^"]*"' | head -n 1 | cut -d'"' -f4
}

# The address of #n's change or review agent in hc, live before finished, or nothing.
agent_of() { # agent_of <issue> change|review
    command -v hc >/dev/null || return 0
    local labels=(--label "fx.repo=$(repo_label)" --label "fx.issue=$1" --label "fx.role=$2")
    { hc ls --json "${labels[@]}"; hc ls --all --json "${labels[@]}"; } 2>/dev/null | address || true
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

label() {
    local n=$1 stage=$2 kind=${3:-} needs_you=${4:-} l
    if [[ $stage != none ]]; then
        contains "$stage" "${STAGES[@]}" || die "unknown stage '$stage'; one of: ${STAGES[*]}, none"
    fi
    [[ -z $kind ]] || contains "$kind" "${KINDS[@]}" || die "unknown kind label '$kind'; one of: ${KINDS[*]}"
    local args=() have=
    while IFS= read -r l; do
        if [[ $l == "needs you" && -n $needs_you ]]; then
            have=1
        elif [[ $l == "needs you" || ($l == yolo && $stage == none) ]]; then
            args+=(--remove-label "$l")
        elif [[ $l != "$stage" ]] && contains "$l" "${STAGES[@]}"; then
            args+=(--remove-label "$l")
        elif [[ -n $kind && $l != "$kind" ]] && contains "$l" "${KINDS[@]}"; then
            args+=(--remove-label "$l")
        fi
    done < <(gh issue view "$n" --json labels --jq '.labels[].name')
    [[ $stage == none ]] || args+=(--add-label "$stage")
    [[ -z $kind ]] || args+=(--add-label "$kind")
    [[ -z $needs_you || -n $have ]] || args+=(--add-label "needs you")
    ((${#args[@]} == 0)) || gh issue edit "$n" "${args[@]}" >/dev/null ||
        die "could not set #$n's labels; if one is missing from the repository, run fx:init"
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
        pi) template='pi --name {name} {prompt}' ;;
        *) die "no command is set for starting '$agent'; set one with: git config fx.agents.$agent '<command> {prompt}'" ;;
        esac
    fi
    [[ $template == *"{prompt}"* ]] ||
        die "the command for '$agent' has no {prompt}, so the issue can't reach it; fix it with: git config fx.agents.$agent '<command> {prompt}'"
    printf '%s' "$template"
}

issue_text() {
    gh issue view "$1" --json number,title,body,comments --jq \
        '"#\(.number): \(.title)\n\n\(.body)\n" + ([.comments[] | "\n--- @\(.author.login) commented:\n\(.body)\n"] | join(""))'
}

prompt() {
    local n=$1 branch=$2 base=$3 yolo=$4
    cat <<EOF
You are fx's change agent for GitHub issue #$n, in this worktree, on the branch \`$branch\`, made from \`$base\`. Other issues are being worked on in other worktrees; touch nothing outside this one.

Read $(native "$PLUGIN/skills/go/references/change.md") and follow it. fx's script is $(native "$SELF"); run it with bash.
${yolo:+
This is a yolo change: the person chose to skip the proposal and their approval, so go straight to building, as for \`spec: no\`. The review and the merge still apply.
}
The issue:

$(issue_text "$n")

$(printf "$ROLE_MARKER" change)
EOF
}

review_prompt() {
    local n=$1 branch=$2 base=$3 pr=$4
    cat <<EOF
You are fx's reviewer for GitHub issue #$n: review the change on the branch \`$branch\` in this worktree, against \`$base\`, and its pull request #$pr. You did not write it, and you change nothing.

Read $(native "$PLUGIN/skills/review/references/reviewing.md") and follow it. fx's script is $(native "$SELF"); run it with bash.

The issue:

$(issue_text "$n")

$(printf "$ROLE_MARKER" review)
EOF
}

# How go starts an agent: in a herdr tab when this runs inside a herdr terminal, which herdr-core
# marks with HC_TERMINAL_ID, or else by printing the command for the person to run.
# `git config fx.launcher <herdr|print>` overrides the choice.
launcher() {
    local chosen
    chosen=$(git -C "$root" config --get fx.launcher || true)
    case "$chosen" in
    herdr | print) printf '%s' "$chosen" ;;
    "") if [[ -n ${HC_TERMINAL_ID:-} ]] && command -v hc >/dev/null; then echo herdr; else echo print; fi ;;
    *) die "fx.launcher is '$chosen'; set it to herdr or print with: git config fx.launcher <herdr|print>" ;;
    esac
}

# Double quotes keep $, `, " and \ literal only when escaped. Replacements here and below are
# made in plain assignments: inside double quotes, bash before 4.3 keeps a replacement's quotes.
dquote() {
    local s=${1//\\/\\\\}
    s=${s//\"/\\\"}
    s=${s//\$/\\\$}
    s=${s//\`/\\\`}
    printf '%s' "$s"
}

# The shell the person will paste go's command into. The script itself always runs in bash, even
# on Windows, where it is Git Bash; there the person's terminal is most likely PowerShell.
# `git config fx.shell <bash|powershell>` overrides the guess.
paste_shell() {
    local chosen
    chosen=$(git -C "$root" config --get fx.shell || true)
    case "$chosen" in
    bash | powershell) printf '%s' "$chosen" ;;
    "") case "$(uname -s)" in MINGW* | MSYS* | CYGWIN*) echo powershell ;; *) echo bash ;; esac ;;
    *) die "fx.shell is '$chosen'; set it to bash or powershell with: git config fx.shell <bash|powershell>" ;;
    esac
}

bash_command() {
    local wt=$1 file=$2 name=$3 word q command=()
    shift 3
    for word in "$@"; do
        word=${word//"{name}"/"$name"}
        if [[ $word == *"{prompt}"* ]]; then
            q="\$(cat \"$(dquote "$file")\")"
            command+=("\"$(dquote "${word%%"{prompt}"*}")$q$(dquote "${word#*"{prompt}"}")\"")
        else
            command+=("$(shell_word "$word")")
        fi
    done
    printf 'cd %s && %s' "$(shell_word "$wt")" "${command[*]}"
}

# Windows PowerShell 5.1 mangles double quotes inside the arguments it passes to programs, so the
# agent gets only a short first message, naming the file that holds the prompt.
powershell_command() {
    local wt=$1 file=$2 name=$3 word pointer command=()
    shift 3
    pointer="Your instructions and the GitHub issue to work on are in $(windows_path "$file"). Read that file first and follow it."
    for word in "$@"; do
        word=${word//"{name}"/"$name"}
        word=${word//"{prompt}"/"$pointer"}
        command+=("$(powershell_word "$word")")
    done
    printf 'Set-Location -LiteralPath %s; %s' "$(powershell_word "$(windows_path "$wt")" quote)" "${command[*]}"
}

# A word as a person would type it into PowerShell: bare when it is safe, otherwise in single
# quotes, which keep everything literal but a single quote, written twice.
powershell_word() {
    if [[ -z ${2:-} && $1 =~ ^[A-Za-z0-9_./:\\=-]+$ ]]; then
        printf '%s' "$1"
    else
        local quoted=${1//\'/\'\'}
        printf "'%s'" "$quoted"
    fi
}

windows_path() {
    if command -v cygpath >/dev/null; then cygpath -w "$1"; else printf '%s' "$1"; fi
}

# A word as a person would type it into bash: bare when it is safe, otherwise in double quotes.
shell_word() {
    if [[ $1 =~ ^[A-Za-z0-9_./=:@%+,-]+$ ]]; then printf '%s' "$1"; else printf '"%s"' "$(dquote "$1")"; fi
}

# Outside herdr the first prompt goes in a file of the worktree's own git folder, where it is never committed.
start_agent() {
    local n=$1 role=$2 term=$3 name=$4 wt=$5 text=$6 agent=$7 file=$8 parent=${9:-} words word how
    read -ra words <<<"$(launch_template "$agent")"
    how=$(launcher)
    if [[ $how == herdr ]]; then
        local place where argv=()
        for word in "${words[@]}"; do
            word=${word//"{name}"/"$name"}
            word=${word//"{prompt}"/"$text"}
            argv+=("$word")
        done
        local named=(--name "$term") holder
        holder=$(hc get "$term" --json 2>/dev/null || true)
        # hc keeps names unique among live terminals, and another repository's agent may hold this
        # one. A holder in this worktree without fx.repo is this issue's agent, from an older fx.
        if [[ $holder == *'"state":"live"'* ]]; then
            [[ $holder == *'"fx.repo"'* || $holder != *"\"cwd\":\"$(native "$wt")\""* ]] ||
                die "$term, started by an older fx, is still running in $wt; close it in herdr, then run this again"
            named=()
        fi
        if [[ -n $parent && $(hc get "$parent" --json 2>/dev/null) == *'"state":"live"'* ]]; then
            place=(--parent "$parent" --outlive-parent --no-notify)
            where="in herdr under $parent"
        else
            # --no-parent: the agent must outlive the session that started it.
            place=(--no-parent --label "herdr.space=$(herdr_space)" --label "herdr.tab=tb$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')")
            where="in a new herdr tab"
        fi
        term=$(hc run --bg --keep --json "${place[@]}" ${named[@]+"${named[@]}"} --cwd "$(native "$wt")" \
            --label "fx.repo=$(repo_label)" --label "fx.issue=$n" --label "fx.role=$role" \
            --label "fx.agent=$agent" --label "fx.from=${HC_TERMINAL_ID:-}" -- "${argv[@]}" | address)
        printf '%s started %s\n  agent:    %s\n  terminal: %s\n' "$name" "$where" "$agent" "$term"
        return
    fi
    file="$(git -C "$wt" rev-parse --absolute-git-dir)/$file"
    printf '%s\n' "$text" >"$file"
    if [[ $(paste_shell) == powershell ]]; then
        printf 'start %s in a new PowerShell terminal:\n\n  %s\n' "$name" "$(powershell_command "$wt" "$file" "$name" "${words[@]}")"
    else
        printf 'start %s in a new terminal, with bash or zsh:\n\n  %s\n' "$name" "$(bash_command "$wt" "$file" "$name" "${words[@]}")"
    fi
    command -v "${words[0]}" >/dev/null ||
        printf "\n'%s', the command that starts %s, is not on PATH here; run it where it is\n" "${words[0]}" "$agent"
}

herdr_space() {
    local space=${FX_HERDR_SPACE:-$(git -C "$root" config --get fx.herdrSpace || true)}
    if [[ -z $space ]]; then
        printf 'fx: no herdr space is set for this repository; set it with `git config fx.herdrSpace <space id>`\n' >&2
        exit 3
    fi
    printf '%s' "$space"
}

# Succeeds when an agent can be started in place of `term`, the previous agent's address or empty:
# outside herdr always; in herdr when the agent's command is there, a space is set, and `term` has finished.
ready_to_start() {
    local term=$1 agent=$2 words
    [[ $(launcher) == herdr ]] || return 0
    read -ra words <<<"$(launch_template "$agent")"
    command -v "${words[0]}" >/dev/null || die "'${words[0]}', the command that starts $agent, is not installed or not on PATH"
    herdr_space >/dev/null
    if [[ -n $term ]]; then
        # rm removes only a finished terminal, so a failure means the agent is still there.
        hc rm "$term" >/dev/null 2>&1 || return 1
    fi
}

go() {
    local n=$1 agent=${2:-} yolo=${3:-} meta state title labels
    agent=${agent:-$(git -C "$root" config --get fx.agent || echo claude)}
    launch_template "$agent" >/dev/null
    meta=$(gh issue view "$n" --json state,title,labels --jq '[.state, .title, ([.labels[].name] | join(","))] | join("\t")') ||
        die "could not read #$n from GitHub"
    IFS=$'\t' read -r state title labels <<<"$meta"
    [[ $state == OPEN ]] || die "#$n is closed"
    case ",$labels," in
    *",parent,"*) die "#$n is a parent; start one of its sub-issues instead" ;;
    *",needs info,"*) die "#$n needs information first; run fx:triage $n to answer its questions" ;;
    esac

    local term
    term=$(agent_of "$n" change)
    if ! ready_to_start "$term" "$agent"; then
        printf '#%s is already running in herdr as %s\n' "$n" "$term"
        return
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
    label "$n" building
    if [[ -n $yolo ]]; then
        gh issue edit "$n" --add-label yolo >/dev/null || die "could not label #$n 'yolo'; if the label is missing, run fx:init"
    fi
    printf '#%s has its worktree%s\n  branch:   %s\n  worktree: %s\n' "$n" "${yolo:+, as a yolo change: no proposal}" "$branch" "$wt"
    start_agent "$n" change "$(terminal "$n")" "fx #$n" "$wt" "$(prompt "$n" "$branch" "$base" "$yolo")" "$agent" fx-prompt.md
}

# The open pull request of #n's branch, or nothing.
pull_request() {
    gh pr list --head "$1" --state open --json number --jq '.[0].number // empty'
}

review() {
    local n=$1 agent=${2:-} branch wt pr base term
    agent=${agent:-$(git -C "$root" config --get fx.reviewAgent || git -C "$root" config --get fx.agent || echo claude)}
    launch_template "$agent" >/dev/null
    branch=$(branch_of "$n")
    wt=${branch:+$(worktree_of "$branch")}
    [[ -n $wt ]] || die "#$n has no worktree to review; start it with fx:go $n"
    pr=$(pull_request "$branch")
    [[ -n $pr ]] || die "#$n's branch has no open pull request for the review to go on; push $branch and open a draft one"
    [[ -z $(git -C "$wt" status --porcelain) ]] || die "#$n's worktree has uncommitted changes; commit them, so the review sees what will merge"
    base=$(gh pr view "$pr" --json baseRefName --jq .baseRefName)
    term=$(agent_of "$n" review)
    local reviewer='' idle='"status":\{[^}]*"state":"done"'
    [[ $(launcher) != herdr || -z $term ]] || reviewer=$(hc get "$term" --json 2>/dev/null || true)
    # A reviewer that has handed in its review stays open, idle, so it reviews the new commit itself.
    if [[ $reviewer == *'"state":"live"'* && $reviewer == *"\"fx.agent\":\"$agent\""* && $reviewer =~ $idle ]]; then
        local head last
        head=$(git -C "$wt" rev-parse HEAD)
        last=$(latest_review "$pr")
        hc send "$term" "The change on \`$branch\` is now at $head${last:+, after your review of ${last#* }}. Review it again as $(native "$PLUGIN/skills/review/references/reviewing.md") says under \"Reviewing again\"." >/dev/null 2>&1 ||
            die "could not reach $term, #$n's reviewer; close it, then run fx:review $n again"
        printf 'asked %s to review #%s again, at %s\n' "$term" "$n" "${head:0:12}"
        return
    fi
    if ! ready_to_start "$term" "$agent"; then
        printf '#%s is already being reviewed in herdr as %s\n' "$n" "$term"
        return
    fi
    start_agent "$n" review "$(review_terminal "$n")" "review #$n" "$wt" "$(review_prompt "$n" "$branch" "$base" "$pr")" "$agent" fx-review-prompt.md "$(agent_of "$n" change)"
}

# Posts a review on #n's pull request, marked with the commit it reviewed, and acts on its verdict.
reviewed() {
    local n=$1 verdict=$2 file=$3 branch wt pr sha body
    [[ $verdict == clean || $verdict == findings ]] || usage
    [[ -f $file ]] || die "no review at $file"
    branch=$(branch_of "$n")
    wt=${branch:+$(worktree_of "$branch")}
    [[ -n $wt ]] || die "#$n has no worktree"
    pr=$(pull_request "$branch")
    [[ -n $pr ]] || die "#$n's branch has no open pull request"
    sha=$(git -C "$wt" rev-parse HEAD)
    body="$(cat "$file")

<sub>fx review of ${sha:0:12}</sub> <!-- fx:review verdict=$verdict sha=$sha -->"
    gh pr comment "$pr" --body "$body" >/dev/null || die "could not post the review on pull request #$pr"
    printf 'posted the review on pull request #%s\n' "$pr"
    local term msg
    if [[ $verdict == clean ]]; then
        gh pr ready "$pr" >/dev/null 2>&1 || true
        label "$n" "ready to merge" "" needs-you
        msg="The review of #$n is clean; tell the person they can merge it with fx:merge $n."
    else
        label "$n" building
        msg="The review of #$n found things to change; it is the latest comment on pull request #$pr. Act on it as your instructions say under 'After a review'."
    fi
    term=$(agent_of "$n" change)
    if [[ $(launcher) == herdr && -n $term ]] && hc send "$term" "$msg" >/dev/null 2>&1; then
        printf 'told %s, #%s'"'"'s change agent\n' "$term" "$n"
    else
        printf 'tell #%s'"'"'s change agent: %s\n' "$n" "$msg"
    fi
}

tell_starter() {
    local n=$1 msg=$2 from term pattern='"fx\.from":"([^"]+)"'
    term=$(agent_of "$n" change)
    [[ $(launcher) == herdr && -n $term && $(hc get "$term" --json 2>/dev/null) =~ $pattern ]] || return 0
    from=${BASH_REMATCH[1]}
    [[ $from != "${HC_TERMINAL_ID:-}" && $(hc get "$from" --json 2>/dev/null) == *'"state":"live"'* ]] || return 0
    hc send "$from" "$msg" >/dev/null 2>&1 && printf 'told %s, which started #%s\n' "$from" "$n"
    return 0
}

# The issue whose worktree this is, from its fx/<issue>-… branch.
current_issue() {
    local branch
    branch=$(git branch --show-current 2>/dev/null) || return 1
    [[ $branch =~ ^fx/([0-9]+)- ]] || return 1
    printf '%s' "${BASH_REMATCH[1]}"
}

# Deletes #n's branch on origin, then stops its agents and removes its worktree and local branch.
# Windows won't remove a folder a running program is in, so the agents go first. Run from inside
# the worktree under its own agent, stopping that agent ends this session, so the rest carries on
# apart from it. `done` names what happened, such as "dropped".
remove_change() {
    local n=$1 done=$2 branch wt inside='' terms=() t
    branch=$(branch_of "$n")
    wt=${branch:+$(worktree_of "$branch")}
    for t in $(agent_of "$n" change) $(agent_of "$n" review); do terms+=("$t"); done
    if [[ -n $wt ]]; then
        case "$(pwd -P)/" in "$(cd "$wt" && pwd -P)/"*) inside=1 ;; esac
    fi
    if [[ -n $branch ]] && git -C "$root" ls-remote --exit-code --heads origin "$branch" >/dev/null 2>&1; then
        git -C "$root" push -q origin --delete "$branch" && printf 'deleted %s on origin\n' "$branch"
    fi

    local rest='cd "$1"
        for t in $2; do
            hc kill "$t" >/dev/null 2>&1
            for _ in 1 2 3 4 5; do sleep 1; hc rm "$t" >/dev/null 2>&1 && break; done
        done
        if [ -n "$3" ]; then
            for _ in 1 2 3 4 5; do git worktree remove --force "$3" 2>/dev/null && break; sleep 1; done
        fi
        if [ -n "$4" ]; then git branch -q -D "$4"; fi'
    local args=("$root" "${terms[*]:-}" "$wt" "$branch")
    if [[ -n $inside && ${#terms[@]} -eq 0 ]]; then
        case "$(uname -s)" in
        MINGW* | MSYS* | CYGWIN*)
            printf '%s #%s, apart from its worktree and local branch: close this session, then run fx:drop %s from the main checkout to remove %s and %s\n' "$done" "$n" "$n" "$wt" "$branch"
            return
            ;;
        esac
        cd "$root"
        bash -c "$rest" _ "${args[@]}"
        printf 'removed %s, the folder this session is in, and deleted %s; close this session\n' "$wt" "$branch"
        printf '%s #%s\n' "$done" "$n"
        return
    fi
    if [[ -n $inside ]]; then
        printf '%s #%s; stopping %s, which ends this session, then removing %s and %s\n' "$done" "$n" "${terms[*]}" "$wt" "$branch"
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
    ((${#terms[@]} == 0)) || printf 'stopped %s\n' "${terms[*]}"
    [[ -z $wt ]] || printf 'removed %s\n' "$wt"
    [[ -z $branch ]] || printf 'deleted %s\n' "$branch"
    printf '%s #%s\n' "$done" "$n"
}

has_change() {
    [[ -n $(branch_of "$1")$(agent_of "$1" change)$(agent_of "$1" review) ]]
}

drop() {
    local n=$1 branch pr
    has_change "$n" || die "#$n has no change to drop"
    branch=$(branch_of "$n")
    if [[ -n $branch ]]; then
        for pr in $(gh pr list --head "$branch" --state open --json number --jq '.[].number'); do
            gh pr close "$pr" >/dev/null
            printf 'closed pull request #%s\n' "$pr"
        done
    fi
    label "$n" none
    remove_change "$n" dropped
}

# The latest fx review on a pull request, as `<verdict> <sha>`.
latest_review() {
    gh pr view "$1" --json comments --jq '
        [.comments[].body | capture("<!-- fx:review verdict=(?<v>[a-z]+) sha=(?<s>[0-9a-f]+) -->")] | last // empty
        | "\(.v) \(.s)"'
}

# The path of fx's copy of LiteLLM's prices per model, or nothing when there is no copy and none
# can be had.
prices_file() {
    local file="${FX_HOME:-$HOME/.fx}/prices.json"
    # -mtime +0 is a day old or more.
    if [[ ! -s $file || -n $(find "$file" -mtime +0 2>/dev/null) ]]; then
        mkdir -p "$(dirname "$file")"
        if gh api repos/BerriAI/litellm/contents/model_prices_and_context_window.json -H 'Accept: application/vnd.github.raw' 2>/dev/null |
            jq -c 'with_entries(select(.value | type == "object" and .input_cost_per_token != null)
                | .value |= {input_cost_per_token, output_cost_per_token, cache_read_input_token_cost, cache_creation_input_token_cost,
                    cache_creation_input_token_cost_above_1hr})' \
                >"$file.new" 2>/dev/null && [[ -s $file.new ]]; then
            mv "$file.new" "$file"
        else
            rm -f "$file.new"
        fi
    fi
    [[ ! -s $file ]] || printf '%s' "$file"
}

# What the agents' own session records say was spent in a worktree, as lines of
# `<stage> TAB <agent> TAB <model> TAB <tokens in> TAB <tokens out> TAB <dollars>`, tokens in
# counting cached ones and dollars empty when a model has no price.
cost() {
    local wt approved_at=${2:-} prices_file=${3:-} marker dir needle file
    command -v jq >/dev/null || return 0
    # Each `|| true` below: an agent may be part way through writing a line, and a store may hold
    # nothing for this worktree. What was read still counts.
    wt=$(native "$1")
    marker=$(printf "$ROLE_MARKER" review)
    needle="$(basename "$wt")\""
    [[ -n $prices_file ]] || prices_file=/dev/null
    local ends_with_marker='if type == "string" then . else ([.[]? | .text? // empty] | join("\n")) end | sub("\\s+$"; "") | endswith($marker)'
    {
        dir="${CLAUDE_CONFIG_DIR:-$HOME/.claude}/projects/$(printf '%s' "$wt" | tr -c 'A-Za-z0-9' '-')"
        [[ ! -d $dir ]] || find "$dir" -name '*.jsonl' -exec jq -c --arg marker "$marker" '
            if .type == "assistant" and .message.usage != null and .message.model != "<synthetic>" then
                .message.usage as $u
                | {session: .sessionId, agent: "Claude Code", id: .message.id, time: .timestamp, model: .message.model,
                    input: $u.input_tokens, cache_read: $u.cache_read_input_tokens, cache_write: $u.cache_creation_input_tokens,
                    cache_write_1h: $u.cache_creation.ephemeral_1h_input_tokens, output: $u.output_tokens}
            elif .type == "user" and (.message.content | '"$ends_with_marker"') then {session: .sessionId, review: true}
            else empty end' {} + 2>/dev/null || true

        # Codex and pi file sessions by date or by their own spelling of the folder, so fx looks
        # in each session's first record for the folder it ran in.
        dir="${CODEX_HOME:-$HOME/.codex}/sessions"
        [[ ! -d $dir ]] || find "$dir" -name '*.jsonl' -exec grep -lF "$needle" {} + 2>/dev/null | while IFS= read -r file; do
            jq -c -n --arg wt "$wt" --arg marker "$marker" '
                foreach inputs as $r ({};
                    if $r.type == "session_meta" then {ok: (($r.payload.cwd // "" | gsub("\\\\"; "/")) == $wt), session: $r.payload.id}
                    elif $r.type == "turn_context" then .model = $r.payload.model else . end;
                    select(.ok)
                    | if $r.type == "token_usage_record" then
                        $r.payload.usage as $u
                        | {session, agent: "Codex", time: $r.timestamp, model: (.model // "unknown"),
                            input: ($u.input_tokens - ($u.cached_input_tokens // 0)), cache_read: $u.cached_input_tokens,
                            cache_write: $u.cache_write_input_tokens, output: $u.output_tokens}
                    elif $r.type == "response_item" and $r.payload.type == "message" and $r.payload.role == "user"
                        and ($r.payload.content | '"$ends_with_marker"') then {session, review: true}
                    else empty end)' "$file" 2>/dev/null || true
        done || true

        dir="${PI_CODING_AGENT_SESSION_DIR:-${PI_CODING_AGENT_DIR:-$HOME/.pi/agent}/sessions}"
        [[ ! -d $dir ]] || find "$dir" -name '*.jsonl' -exec grep -lF "$needle" {} + 2>/dev/null | while IFS= read -r file; do
            jq -c -n --arg wt "$wt" --arg marker "$marker" '
                foreach inputs as $r ({};
                    if $r.type == "session" then {ok: (($r.cwd // "" | gsub("\\\\"; "/")) == $wt), session: $r.id} else . end;
                    select(.ok and $r.type == "message")
                    | if $r.message.role == "assistant" and $r.message.usage != null then
                        $r.message.usage as $u
                        | {session, agent: "pi", time: $r.timestamp, model: $r.message.model, input: $u.input, cache_read: $u.cacheRead,
                            cache_write: $u.cacheWrite, output: $u.output, usd: $u.cost.total}
                    elif $r.message.role == "user" and ($r.message.content | '"$ends_with_marker"') then {session, review: true}
                    else empty end)' "$file" 2>/dev/null || true
        done || true
    } | jq -r -s --arg approved_at "$approved_at" --slurpfile prices "$prices_file" '
        ($prices[0] // {}) as $prices
        | (map(select(.review) | .session) | unique) as $reviews
        | map(select(.review | not))
        # Claude Code writes a message once for each part of it, with the same usage.
        | (map(select(.id != null)) | group_by(.id) | map(last)) + map(select(.id == null))
        | map(. as $u | $prices[$u.model // ""] as $p
            | .input += 0 | .cache_read += 0 | .cache_write += 0 | .cache_write_1h += 0 | .output += 0
            | .usd = (if .usd != null then .usd
                elif $p then .input * $p.input_cost_per_token + .output * ($p.output_cost_per_token // 0)
                    + .cache_read * ($p.cache_read_input_token_cost // $p.input_cost_per_token)
                    + (.cache_write - .cache_write_1h) * ($p.cache_creation_input_token_cost // $p.input_cost_per_token)
                    + .cache_write_1h * ($p.cache_creation_input_token_cost_above_1hr // $p.cache_creation_input_token_cost // $p.input_cost_per_token)
                else null end)
            | .stage = (if ($reviews | index($u.session)) != null then "Review"
                elif $approved_at != "" and (.time // "") < $approved_at then "Proposal" else "Build" end))
        | group_by([(.stage as $stage | ["Proposal", "Build", "Review"] | index($stage)), .agent, .model])[]
        | [.[0].stage, .[0].agent, .[0].model, (map(.input + .cache_read + .cache_write) | add), (map(.output) | add),
            (if any(.[]; .usd == null) then "" else (map(.usd) | add) end)]
        | join("\t")'
}

COST_AWK='function human(n) { return n >= 1000000 ? sprintf("%.1fM", n / 1000000) : n >= 1000 ? sprintf("%.1fk", n / 1000) : sprintf("%d", n) }
function dollars(usd, unpriced, rows) { return unpriced == rows ? "?" : sprintf("%s$%.2f", unpriced ? ">" : "", usd) }'

# go labels an issue building when it starts, so the approval is the first building after proposed.
approved_at() {
    repo_name
    gh api "repos/$REPO_OWNER/$REPO_NAME/issues/$1/events?per_page=100" --jq '
        [.[] | select(.event == "labeled") | {t: .created_at, l: .label.name}] as $labelled
        | ($labelled | map(select(.l == "proposed")) | first | .t) as $proposed
        | if $proposed then ($labelled | map(select(.l == "building" and .t >= $proposed)) | first | .t // "") else "" end' 2>/dev/null || true
}

# Never fails: the change has merged by now.
record_cost() {
    local n=$1 wt=$2 lines body
    if ! command -v jq >/dev/null; then
        printf 'the cost of #%s was not recorded: jq is not installed\n' "$n"
        return 0
    fi
    lines=$(cost "$wt" "$(approved_at "$n")" "$(prices_file)" || true)
    if [[ -z $lines ]]; then
        printf 'the cost of #%s was not recorded: no agent kept a record of a session in %s\n' "$n" "$wt"
        return 0
    fi
    body=$(awk -F'\t' "$COST_AWK"'
        { rows++; tin += $4; tout += $5; usd += $6; if ($6 == "") unpriced++
          row[rows] = sprintf("| %s | %s | %s | %s | %s | %s |", $1, $2, $3, human($4), human($5), $6 == "" ? "?" : sprintf("$%.2f", $6)) }
        END {
            if (unpriced == rows) print "**This issue cost " human(tin + tout) " tokens.** fx has no price for the models it used."
            else printf "**This issue cost %s$%.2f** at API prices.\n", unpriced ? "at least " : "", usd
            print "\n| Stage | Agent | Model | Tokens in | Tokens out | Cost |\n| --- | --- | --- | ---: | ---: | ---: |"
            for (i = 1; i <= rows; i++) print row[i]
            printf "| **Total** | | | **%s** | **%s** | **%s** |\n", human(tin), human(tout), dollars(usd, unpriced, rows)
            print "\nTokens in include cached ones."
            if (unpriced && unpriced < rows) print "A `?` is a model fx has no price for; the total leaves it out."
        }' <<<"$lines")
    if gh issue comment "$n" --body "$body

<sub>fx</sub> <!-- fx:cost -->" >/dev/null 2>&1; then
        printf 'recorded the cost of #%s on the issue\n' "$n"
    else
        printf 'the cost of #%s was not recorded: could not comment on the issue\n' "$n"
    fi
}

merge() {
    local n=$1 subject=$2 file=$3 skip=${4:-} branch wt pr head verdict sha
    [[ $subject =~ ^(feat|fix|perf|docs|chore|refactor|test|build|ci|style|revert)(\([a-z0-9._/-]+\))?!?:\ [^[:space:]] ]] ||
        die "the subject isn't a Conventional Commit, such as 'fix(delivery): send each reminder once': $subject"
    ((${#subject} <= 72)) || die "the subject is ${#subject} characters; keep it to 72"
    [[ -f $file ]] || die "no commit message body at $file"
    branch=$(branch_of "$n")
    wt=${branch:+$(worktree_of "$branch")}
    [[ -n $wt ]] || die "#$n has no change to merge"
    pr=$(pull_request "$branch")
    [[ -n $pr ]] || die "#$n's branch has no open pull request"
    [[ -z $(git -C "$wt" status --porcelain) ]] || die "#$n's worktree has uncommitted changes, which the review hasn't seen"

    head=$(gh pr view "$pr" --json headRefOid --jq .headRefOid)
    if [[ -z $skip ]]; then
        read -r verdict sha <<<"$(latest_review "$pr")"
        [[ -n $verdict ]] || die "pull request #$pr has no fx review; run fx:review $n"
        [[ $verdict == clean ]] || die "the latest review of pull request #$pr found things to change; fix them and run fx:review $n again"
        [[ $sha == "$head" ]] || die "pull request #$pr has commits since its last review; run fx:review $n again"
    fi
    [[ $(git -C "$wt" rev-parse HEAD) == "$head" ]] || die "#$n's worktree isn't at the pull request's commit; push or pull it first"
    if [[ -z $skip ]]; then
        local failing
        failing=$(gh pr checks "$pr" --json bucket --jq '[.[] | select(.bucket == "fail" or .bucket == "pending")] | length' 2>/dev/null || echo 0)
        [[ ${failing:-0} == 0 ]] || die "pull request #$pr has checks that failed or haven't finished; see them with: gh pr checks $pr"
    fi

    # The proposal is archived into the same commit, so the change stays one commit.
    local base name archived=()
    base=$(gh pr view "$pr" --json baseRefName --jq .baseRefName)
    git -C "$wt" fetch -q origin "$base" 2>/dev/null || true
    while IFS= read -r name; do
        [[ -n $name && $name != archive ]] || continue
        [[ -d $wt/openspec/changes/$name ]] || continue
        command -v openspec >/dev/null || die "the proposal $name needs archiving, which needs the openspec CLI: npm install -g @fission-ai/openspec"
        (cd "$wt" && openspec archive "$name" -y >/dev/null) || die "openspec could not archive $name; see: openspec archive $name -y"
        archived+=("$name")
    done < <(git -C "$wt" diff --name-only "origin/$base...HEAD" -- openspec/changes/ 2>/dev/null | cut -d/ -f3 | sort -u)
    if ((${#archived[@]})); then
        git -C "$wt" add -A openspec
        git -C "$wt" commit -q -m "chore(spec): archive ${archived[*]}"
        git -C "$wt" push -q origin "$branch" || die "could not push the archived proposal to $branch"
        printf 'archived %s\n' "${archived[*]}"
    fi

    local message
    message=$(cat "$file")
    grep -qE "^(Fixes|Closes|Resolves) #$n\b" <<<"$message" || message="$message

Fixes #$n"
    gh pr merge "$pr" --squash --subject "$subject" --body "$message" >/dev/null ||
        die "GitHub refused to merge pull request #$pr; see it with: gh pr view $pr --web"
    printf 'merged pull request #%s as: %s\n' "$pr" "$subject"
    label "$n" merged
    if [[ $(git -C "$root" symbolic-ref -q --short HEAD) == "$base" ]]; then
        git -C "$root" fetch -q origin "$base" && git -C "$root" merge -q --ff-only FETCH_HEAD
    else
        git -C "$root" fetch -q origin "$base:$base"
    fi >/dev/null 2>&1 || printf 'the change merged, but your %s is not up to date; run git pull on it\n' "$base"
    record_cost "$n" "$wt"
    tell_starter "$n" "#$n merged as $subject"
    remove_change "$n" merged
}

close() {
    local n=$1
    ! has_change "$n" || die "#$n still has a change; drop it first with fx:drop $n"
    gh issue close "$n" --reason "not planned" >/dev/null || die "could not close #$n on GitHub"
    label "$n" none
    printf 'closed #%s as not planned\n' "$n"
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

# What fx needs from each agent, as `<skill> <where it comes from>`. The README in
# galpin/fx says why each is needed and how to install it.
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
    pi) printf '%s\n' "$root/.pi/skills" "$root/.agents/skills" "$HOME/.pi/agent/skills" "$HOME/.agents/skills" ;;
    esac
}

plugin_dirs() {
    case "$1" in
    claude) printf '%s\n' "$HOME/.claude/plugins" ;;
    codex) printf '%s\n' "$HOME/.codex" ;;
    pi) printf '%s\n' "$HOME/.pi/agent/git" "$HOME/.pi/agent/npm" ;;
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
    local agents=() agent entry name from row missing='' openspec=''
    [[ -d $root/openspec ]] && openspec=1
    for agent in claude codex pi; do
        command -v "$agent" >/dev/null && agents+=("$agent")
    done
    if ((${#agents[@]} == 0)); then
        agents=(claude codex pi)
        printf 'none of claude, codex and pi is on PATH, so all are shown\n\n'
    fi

    printf '%-28s %-10s' SKILL FROM
    printf ' %-9s' "${agents[@]}"
    printf '\n'
    for entry in "${REQUIRED[@]}"; do
        read -r name from <<<"$entry"
        [[ $from != OpenSpec || -n $openspec ]] || continue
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
        [[ ${verify[*]} == *.agents/skills/* ]] || printf '  Codex and pi read .agents/skills; copy it there too\n'
    fi

    printf '\ntools:\n'
    local tool
    for tool in git gh hc jq openspec; do
        if [[ $tool == openspec && -z $openspec ]]; then
            printf '  %-9s not needed: this repository has no openspec folder, so fx works without OpenSpec\n' "$tool"
        elif ! command -v "$tool" >/dev/null; then
            case "$tool" in
            hc) printf '  %-9s missing: optional; fx:go prints the command to start each agent instead of opening a herdr tab\n' "$tool" ;;
            jq) printf '  %-9s missing: optional; in herdr, fx:issues shows no agent states without it\n' "$tool" ;;
            *) printf '  %-9s missing\n' "$tool"; missing=1 ;;
            esac
        elif [[ $tool == gh ]] && ! gh auth status >/dev/null 2>&1; then
            printf '  %-9s not signed in: run `gh auth login`\n' gh
            missing=1
        else
            printf '  %-9s ok\n' "$tool"
        fi
    done
    if command -v pi >/dev/null; then
        printf '\npi:\n'
        local package lost installed dir
        for package in @juicesharp/rpiv-ask-user-question pi-herdr-ask-user-bridge; do
            installed=
            for dir in "$HOME/.pi/agent/npm/node_modules/$package" "$HOME"/.pi/agent/git/*/*/"${package#*/}"; do
                [[ -d $dir ]] && installed=1
            done
            if [[ -n $installed ]]; then
                printf '  %-26s ok\n' "${package#*/}"
            else
                case "$package" in
                pi-herdr*) lost="in herdr, a pi agent waiting on a question doesn't show as blocked" ;;
                *) lost='pi asks its questions in chat' ;;
                esac
                printf '  %-26s missing: optional; %s. Install it with `pi install npm:%s`\n' "${package#*/}" "$lost" "$package"
            fi
        done
    fi
    if [[ $(launcher) == herdr ]]; then
        printf '\nfx:go: opens a herdr tab for each agent\n'
    else
        printf '\nfx:go: prints the command to start each agent (no herdr terminal detected)\n'
    fi
    [[ -z $missing ]]
}

# Creates the labels fx uses that the repository lacks, matching names in any case. First it renames an
# earlier fx's `fx: <name>` to <name>, or merges it into an existing <name>, renamed to fx's spelling
# since fx compares labels exactly.
init() {
    local have wanted entry name colour old new kind numbers n created='' renamed='' merged=''
    wanted=("needs info=d93f0b" "parent=5319e7" "ready=0e8a16" "queued=c5def5" "proposing=bfd4f2" "proposed=fef2c0"
        "building=1d76db" "ready to merge=0e8a16" "failed=b60205" "merged=6f42c1" "needs you=e99695" "yolo=fbca04")
    have=$(gh label list --limit 1000 --json name --jq '.[].name') ||
        die "could not read this repository's labels from GitHub"
    for entry in "${wanted[@]}"; do
        name=${entry%=*}
        old=$(grep -ixF "fx: $name" <<<"$have" | head -n 1 || true)
        new=$(grep -ixF "$name" <<<"$have" | head -n 1 || true)
        if [[ -n $old && -n $new ]]; then
            # Deleted last, so running init again finishes a run that failed partway. shortcut: lists at
            # most 1000 issues and 1000 pull requests per label; page with gh api if a repository needs more.
            for kind in issue pr; do
                numbers=$(gh "$kind" list --label "$old" --state all --limit 1000 --json number --jq '.[].number') ||
                    die "could not list what is labelled '$old'; run fx:init again"
                for n in $numbers; do
                    gh "$kind" edit "$n" --add-label "$new" >/dev/null || die "could not label #$n '$new'; run fx:init again"
                done
            done
            gh label delete "$old" --yes >/dev/null || die "could not delete the label '$old'; run fx:init again"
            merged+="${merged:+, }$name"
        fi
        old=${new:-$old}
        if [[ -n $old && $old != "$name" ]]; then
            gh label edit "$old" --name "$name" >/dev/null || die "could not rename the label '$old' to '$name'"
            renamed+="${renamed:+, }$name"
            have+=$'\n'$name
        fi
    done
    have=$(tr '[:upper:]' '[:lower:]' <<<"$have")
    for name in "${KINDS[@]}"; do wanted+=("$name=ededed"); done
    for entry in "${wanted[@]}"; do
        name=${entry%=*}
        colour=${entry##*=}
        if ! grep -qxF "$(printf '%s' "$name" | tr '[:upper:]' '[:lower:]')" <<<"$have"; then
            gh label create "$name" --color "$colour" >/dev/null || die "could not create the label '$name'"
            created+="${created:+, }$name"
        fi
    done
    [[ -z $merged ]] || printf 'merged labels into existing ones: %s\n' "$merged"
    [[ -z $renamed ]] || printf 'renamed labels: %s\n' "$renamed"
    [[ -z $created ]] || printf 'created labels: %s\n' "$created"
    [[ -n $merged$renamed$created ]] || printf 'labels: all there\n'
}

# Each of this repository's change agents as `<issue> TAB <address> TAB <state>`: blocked, working,
# done, idle, exited, or empty when hc knows no status for it.
agents() {
    local t
    for t in $(hc ls --all --json --label "fx.repo=$(repo_label)" --label fx.role=change 2>/dev/null | jq -r '(.terminals // .)[].address'); do
        hc get "$t" --json 2>/dev/null | jq -r '
        (.status | if type == "object" then (.state // .status // "") elif type == "string" then . else "" end) as $status
        | (if (.state // "") | test("finished|exited|dead"; "i") then "exited" else $status end) as $agent
        | "\(.labels["fx.issue"])\t\(.address)\t\($agent)"' || true
    done
}

# Each issue's change as `<issue> TAB <kind> TAB <description>`, from git and GitHub, for when
# agents' states can't be read: kind is draft or ready for an open pull request, else work.
# macOS still ships bash 3.2, which has no associative arrays, so lookups go through lines of text.
lookup() { # lookup <table> <key> <field>: the field of the table's line whose first field is key
    awk -F'\t' -v k="$2" -v f="$3" '$1 == k { print $f; exit }' <<<"$1"
}

changes() {
    local base branch n count wt prs kind
    base=$(git -C "$root" rev-parse --abbrev-ref HEAD)
    prs=$(gh pr list --state open --limit 200 --json number,isDraft,headRefName --jq '
        .[] | select(.headRefName | test("^fx/[0-9]+-"))
        | [(.headRefName | capture("^fx/(?<n>[0-9]+)-").n), (.number | tostring), (if .isDraft then "draft" else "ready" end)]
        | join("\t")' 2>/dev/null || true)
    while IFS= read -r branch; do
        [[ $branch =~ ^fx/([0-9]+)- ]] || continue
        n=${BASH_REMATCH[1]}
        count=$(lookup "$prs" "$n" 2)
        if [[ -n $count ]]; then
            kind=$(lookup "$prs" "$n" 3)
            if [[ $kind == draft ]]; then printf '%s\tdraft\tdraft PR #%s\n' "$n" "$count"; else printf '%s\tready\tPR #%s\n' "$n" "$count"; fi
            continue
        fi
        count=$(git -C "$root" rev-list --count "$base..$branch" 2>/dev/null || echo 0)
        wt=$(worktree_of "$branch")
        printf '%s\twork\t%s, %s commit%s\n' "$n" "$([[ -n $wt ]] && echo worktree || echo branch)" "$count" "$([[ $count == 1 ]] || echo s)"
    done < <(git -C "$root" for-each-ref --format='%(refname:short)' refs/heads/fx/)
}

next_step() {
    local n=$1 stage=$2 state=$3 needs_you=$4 triaged=$5 known=$6 pr=$7
    case "$stage" in
    proposed) echo "needs you: approve its proposal, with its agent"; return ;;
    "ready to merge") echo "needs you: fx:merge $n"; return ;;
    esac
    case "$state" in
    blocked) echo "needs you: answer in its tab" ;;
    done | idle) echo "needs you: see its tab" ;;
    working | work) echo "" ;;
    draft) echo "" ;;
    ready) echo "needs you: fx:review $n, then fx:merge $n" ;;
    exited) echo "fx:go $n to restart its agent" ;;
    *)
        case "$stage" in
        "needs info") echo "needs you: fx:triage $n" ;;
        parent) echo "break it into sub-issues" ;;
        ready | queued) echo "fx:go $n" ;;
        merged) echo "close it" ;;
        "") if [[ $triaged == 1 ]]; then echo ""; else echo "fx:triage $n"; fi ;;
        *)
            if [[ $needs_you == 1 ]]; then
                echo "needs you"
            elif [[ -n $state || -z $known ]]; then
                echo ""
            else
                echo "fx:go $n to start its agent again"
            fi
            ;;
        esac
        ;;
    esac
}

# Lists open issues with, for each, its agent's state in herdr when those can be read, or else
# where its change stands in git and GitHub.
issues() {
    # Each issue's change as a line of `<issue> TAB <state> TAB <what the column shows>`.
    local n kind text column known=1 table found=''
    if [[ $(launcher) == herdr ]] && command -v jq >/dev/null; then
        column=AGENT
        found=$(agents)
        table=$(while IFS=$'\t' read -r n _ text; do
            [[ -z $n ]] || printf '%s\t%s\t%s\n' "$n" "${text:--}" "${text:-running}"
        done <<<"$found")
    else
        column=CHANGE
        table=$(changes)
    fi

    local rows
    rows=$(gh issue list --state open --limit 200 --json number,title,body,labels --jq '
        def kinds: ["bug", "enhancement", "performance", "documentation", "chore", "question"];
        def stages: ["needs info", "parent", "ready", "queued", "proposing", "proposed", "building", "ready to merge", "failed", "merged"];
        .[]
        | [.labels[].name] as $labels
        | ([$labels[] | select(. as $l | kinds | index($l))] | first // "") as $kind
        | ([$labels[] | select(. as $l | stages | index($l))] | first // "") as $stage
        | (if ($labels | index("yolo")) then "yolo: " else "" end) as $yolo
        | (if ($labels | index("needs you")) then 1 else 0 end) as $needs_you
        | (if $stage != "" or (.body // "" | startswith("<!-- fx:issue v1 ")) or ($labels | index("duplicate")) or ($labels | index("wontfix")) then 1 else 0 end) as $triaged
        | [.number, $kind, $stage, $needs_you, $triaged, $yolo + .title] | map(tostring) | join("\u001f")') ||
        die "could not list issues from GitHub"

    local costs='' branch wt prices
    if command -v jq >/dev/null; then
        prices=$(prices_file)
        costs=$(while IFS= read -r branch; do
            [[ $branch =~ ^fx/([0-9]+)- ]] || continue
            n=${BASH_REMATCH[1]}
            wt=$(worktree_of "$branch")
            [[ -n $wt ]] || continue
            cost "$wt" "" "$prices" | awk -F'\t' -v n="$n" "$COST_AWK"'
                { rows++; tokens += $4 + $5; usd += $6; if ($6 == "") unpriced++ }
                END { if (rows) printf "%s\t%s %s\n", n, dollars(usd, unpriced, rows), human(tokens) }'
        done < <(git -C "$root" for-each-ref --format='%(refname:short)' refs/heads/fx/)) || true
    fi

    local width=8
    [[ $column == CHANGE ]] && width=20
    printf "%-6s %-13s %-15s %-${width}s %-14s %-48s %s\n" "#" KIND STAGE "$column" COST NEXT TITLE
    local stage needs_you triaged title s pr
    # A tab is whitespace to read, so empty fields would collapse; the unit separator isn't.
    while IFS=$'\x1f' read -r n kind stage needs_you triaged title; do
        [[ -n $n ]] || continue
        s=$(lookup "$table" "$n" 2)
        [[ $s == - ]] && s=running
        text=$(lookup "$table" "$n" 3)
        pr=${text#draft }
        printf "%-6s %-13s %-15s %-${width}s %-14s %-48s %s\n" "$n" "$kind" "$stage" "$text" "$(lookup "$costs" "$n" 2)" \
            "$(next_step "$n" "$stage" "$s" "$needs_you" "$triaged" "$known" "$pr")" "$title"
    done <<<"$rows"

    if [[ $column == AGENT ]]; then
        [[ -z $found ]] || printf '\nagents'"'"' terminals: %s\n' "$(awk -F'\t' '{ printf "%s#%s %s", sep, $1, $2; sep = ", " }' <<<"$found")"
    elif [[ $(launcher) == herdr ]]; then
        printf '\njq is not installed, so agents'"'"' states are not shown; install it, e.g. `winget install jqlang.jq` on Windows\n'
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
go | review)
    action=$1 n=${2:-} agent='' yolo=''
    [[ $n =~ ^[0-9]+$ ]] || usage
    shift 2
    while (($#)); do
        case "$1" in
        --agent) [[ ${2:-} =~ ^[a-z0-9-]+$ ]] || usage; agent=$2; shift 2 ;;
        --yolo) [[ $action == go ]] || usage; yolo=1; shift ;;
        *) usage ;;
        esac
    done
    find_root
    if [[ $action == go ]]; then go "$n" "$agent" "$yolo"; else review "$n" "$agent"; fi
    ;;
reviewed)
    [[ ${2:-} =~ ^[0-9]+$ && $# -eq 4 ]] || usage
    find_root
    reviewed "$2" "$3" "$4"
    ;;
merge)
    skip=
    if [[ ${!#} == --skip-checks ]]; then
        skip=1
        set -- "${@:1:$#-1}"
    fi
    if [[ $# -eq 3 ]]; then
        n=$(current_issue) || die "name the issue, or run merge inside an issue's worktree"
        set -- merge "$n" "$2" "$3"
    fi
    [[ ${2:-} =~ ^[0-9]+$ && $# -eq 4 ]] || usage
    find_root
    merge "$2" "$3" "$4" "$skip"
    ;;
close)
    [[ ${2:-} =~ ^[0-9]+$ && $# -eq 2 ]] || usage
    find_root
    close "$2"
    ;;
stage)
    [[ ${2:-} =~ ^[0-9]+$ && $# -ge 3 && $# -le 4 && ( $# -eq 3 || ${4:-} == needs-you ) ]] || usage
    find_root
    label "$2" "$3" "" "${4:-}"
    ;;
drop | open)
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
