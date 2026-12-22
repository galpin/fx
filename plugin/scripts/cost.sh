# shellcheck shell=bash
# What an issue cost, for fx.sh, which sources this: read from the session records Claude Code,
# Codex and pi keep for the issue's worktree. Needs jq.

ROLE_MARKER='<!-- fx:agent role=%s -->'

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
        # One jq for each file: jq stops at a line it can't read, which must not cost the other files.
        [[ ! -d $dir ]] || find "$dir" -name '*.jsonl' -exec jq -c --arg marker "$marker" '
            if .type == "assistant" and .message.usage != null and .message.model != "<synthetic>" then
                .message.usage as $u
                | {session: .sessionId, agent: "Claude Code", id: .message.id, time: .timestamp, model: .message.model,
                    input: $u.input_tokens, cache_read: $u.cache_read_input_tokens, cache_write: $u.cache_creation_input_tokens,
                    cache_write_1h: $u.cache_creation.ephemeral_1h_input_tokens, output: $u.output_tokens}
            elif .type == "user" and (.message.content | '"$ends_with_marker"') then {session: .sessionId, review: true}
            else empty end' {} \; 2>/dev/null || true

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
                            cache_write: $u.cache_write_input_tokens, output: $u.output_tokens,
                            usd: (if .model == "codex-auto-review" then 0 else null end)}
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
    local n=$1 wt=$2 lines body json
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
    json=$(jq -Rnc '[inputs | split("\t") | {stage: .[0], agent: .[1], model: .[2], in: (.[3] | tonumber), out: (.[4] | tonumber),
        usd: (if (.[5] // "") == "" then null else .[5] | tonumber end)}]' <<<"$lines")
    if gh issue comment "$n" --body "$body

<sub>fx</sub> <!-- fx:cost $json -->" >/dev/null 2>&1; then
        printf 'recorded the cost of #%s on the issue\n' "$n"
    else
        printf 'the cost of #%s was not recorded: could not comment on the issue\n' "$n"
    fi
}

# Each issue with a worktree as `<issue> TAB <dollars and tokens>`, such as `$4.12 1.3M`.
issue_costs() { # issue_costs <repository>
    local repository=$1 branch n wt prices
    command -v jq >/dev/null || return 0
    prices=$(prices_file)
    while IFS= read -r branch; do
        [[ $branch =~ ^fx/([0-9]+)- ]] || continue
        n=${BASH_REMATCH[1]}
        wt=$(worktree_of "$branch")
        [[ -n $wt ]] || continue
        cost "$wt" "" "$prices" | awk -F'\t' -v n="$n" "$COST_AWK"'
            { rows++; tokens += $4 + $5; usd += $6; if ($6 == "") unpriced++ }
            END { if (rows) printf "%s\t%s %s\n", n, dollars(usd, unpriced, rows), human(tokens) }' || true
    done < <(git -C "$repository" for-each-ref --format='%(refname:short)' refs/heads/fx/)
}

browse() { # browse <file>
    local opener
    if [[ -n ${BROWSER:-} ]]; then
        "$BROWSER" "$1" >/dev/null 2>&1
        return
    fi
    for opener in xdg-open open; do
        if command -v "$opener" >/dev/null && "$opener" "$1" >/dev/null 2>&1; then return 0; fi
    done
    # Git Bash's start hands its arguments to cmd's, which takes a quoted first one as a window title.
    command -v start >/dev/null && start "" "$(native "$1")" >/dev/null 2>&1
}

# Anyone can comment on a public issue, so only a comment from someone with write access counts.
COST_JSON='[.comments[] | select(.authorAssociation | IN("OWNER", "MEMBER", "COLLABORATOR")) | .body
    | capture("<!-- fx:cost (?<json>\\[.*\\]) -->").json | try fromjson catch empty
    | select(type == "array" and all(.[]; type == "object" and (.usd == null or (.usd | type) == "number")))] | last'

merged_issues() {
    gh issue list --state closed --label merged --json number,title,url,closedAt,comments --limit 1000
}

# The files come from the cost comments alone, so they are the same on any machine.
write_costs() { # write_costs <merged issues as JSON>
    local dir="${FX_HOME:-$HOME/.fx}/${REPO_OWNER}__$REPO_NAME" changes
    mkdir -p "$dir"
    changes=$(jq "map(.cost = ($COST_JSON) | select(.cost)) | sort_by(.closedAt // \"\") | reverse" <<<"$1")
    jq -r --arg repo "$REPO_OWNER/$REPO_NAME" '
        def dollars: (. * 100 | round) as $cents | "$\($cents / 100 | floor).\($cents % 100 + 100 | tostring | .[1:])";
        def cell: (map(select(.usd == null)) | length) as $unpriced
            | if length == 0 then "" elif $unpriced == length then "?"
                else (if $unpriced > 0 then ">" else "" end) + (map(.usd // 0) | add | dollars) end;
        def named: cell + (if length > 0 then " (\(map(.model) | unique | join(", ")))" else "" end);
        def cells(stage): . as $cost | [("Proposal", "Build", "Review") as $stage | $cost | map(select(.stage == $stage)) | stage] + [cell]
            | map("<td>\(. | @html)") | join("");
        . as $changes
        | "<!doctype html>\n<html lang=\"en\">\n<meta charset=\"utf-8\">\n<title>What merged changes cost: \($repo | @html)</title>",
        "<style>:root { color-scheme: light dark } body { font: 15px/1.5 system-ui, sans-serif; margin: 2rem auto; max-width: 60rem; padding: 0 1rem }",
        "table { border-collapse: collapse; width: 100% } th, td { border-bottom: 1px solid color-mix(in srgb, currentColor 20%, transparent); padding: .4rem .6rem; text-align: left }",
        "td + td, th + th + th { text-align: right; font-variant-numeric: tabular-nums } tfoot { font-weight: 600 }</style>",
        "<h1>What merged changes in \($repo | @html) cost</h1>",
        "<table>\n<thead><tr><th>Merged<th>Change<th>Proposal<th>Build<th>Review<th>Total</thead>\n<tbody>",
        ($changes[] | "<tr><td>\((.closedAt // "")[:10])<td><a href=\"\(.url | @html)\">#\(.number)</a> \(.title | @html)\(.cost | cells(named))"),
        "</tbody>\n<tfoot><tr><td><td>Total\($changes | map(.cost[]) | cells(cell))</tfoot>\n</table>",
        "<p>US dollars at API prices, from the cost comment on each issue. <code>?</code> is a model with no price, which a total marked <code>&gt;</code> leaves out.</p>"' \
        <<<"$changes" >"$dir/costs.html"
    # A widget reads costs.json while fx writes it, so it is replaced whole.
    jq --arg repo "$REPO_OWNER/$REPO_NAME" --arg fx "$SELF" --arg now "$(date -u +%Y-%m-%dT%H:%M:%SZ)" '
        def cents: . * 100 | round / 100;
        def usd(stage): map(select(.stage == stage) | .usd // 0) | add // 0 | cents;
        {updated_at: $now, fx: $fx, repository: $repo, issues: map({issue: .number, title, merged_at: .closedAt,
            proposal: (.cost | usd("Proposal")), build: (.cost | usd("Build")), review: (.cost | usd("Review")),
            total: (.cost | map(.usd // 0) | add // 0 | cents), unpriced: (.cost | any(.[]; .usd == null))})}' \
        <<<"$changes" >"$dir/costs.json.tmp" && mv "$dir/costs.json.tmp" "$dir/costs.json"
}

# Session records are read just to post a comment that is missing.
costs() {
    local issues n wt posted='' left_off file
    command -v jq >/dev/null || die "fx:costs needs jq; install it, such as: brew install jq, apt install jq or winget install jqlang.jq"
    repo_name
    issues=$(merged_issues) || die "could not list the merged issues on GitHub; check: gh auth status"
    while IFS= read -r n; do
        [[ -n $n ]] || continue
        wt=$(worktree "$n")
        [[ -n $(cost "$wt" "" /dev/null || true) ]] || continue
        record_cost "$n" "$wt"
        posted=1
    done < <(jq -r ".[] | select(($COST_JSON) == null) | .number" <<<"$issues")
    if [[ -n $posted ]]; then
        issues=$(merged_issues) || die "could not list the merged issues on GitHub; check: gh auth status"
    fi
    write_costs "$issues"

    left_off=$(jq "map(select(($COST_JSON) == null)) | length" <<<"$issues")
    case $left_off in
    0) ;;
    1) printf '1 merged issue has no cost recorded and no session records left, so it is not on the page\n' ;;
    *) printf '%s merged issues have no cost recorded and no session records left, so they are not on the page\n' "$left_off" ;;
    esac
    file="${FX_HOME:-$HOME/.fx}/${REPO_OWNER}__$REPO_NAME/costs.html"
    if browse "$file"; then
        printf 'opened %s\n' "$file"
    else
        printf 'no browser could be opened; the page is at %s\n' "$file"
    fi
}

# The cost so far of each issue with a worktree, as JSON. It reads only this machine, to stay fast.
live_costs() { # live_costs <repository>
    local repository=$1 branch n wt prices
    command -v jq >/dev/null || { echo '[]'; return 0; }
    prices=$(prices_file)
    while IFS= read -r branch; do
        [[ $branch =~ ^fx/([0-9]+)- ]] || continue
        n=${BASH_REMATCH[1]}
        wt=$(worktree_of "$branch")
        [[ -n $wt ]] || continue
        cost "$wt" "" "$prices" | jq -Rn --argjson n "$n" '[inputs | split("\t")] | select(length > 0)
            | {issue: $n, usd: (map(.[5] // "" | select(. != "") | tonumber) | add // 0 | . * 100 | round / 100),
                tokens: (map((.[3] | tonumber) + (.[4] | tonumber)) | add), unpriced: any(.[]; (.[5] // "") == "")}' || true
    done < <(git -C "$repository" for-each-ref --format='%(refname:short)' refs/heads/fx/) | jq -sc .
}
