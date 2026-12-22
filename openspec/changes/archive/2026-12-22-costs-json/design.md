## Context

The widget reads `costs.json` every 30 seconds and runs `fx costs --live` every 60. It needs plain numbers, not the page's formatted cells.

## Decisions

### `costs.json`'s shape

```json
{
  "updated_at": "2026-12-22T10:04:00Z",
  "fx": "/Users/me/.claude/plugins/cache/fx/fx/0.8.0/scripts/fx.sh",
  "repository": "owner/repo",
  "issues": [
    {"issue": 337, "title": "Write costs as JSON for a herdr cost widget", "merged_at": "2026-12-22T10:03:12Z",
     "proposal": 0.62, "build": 3.5, "review": 0.25, "total": 4.37, "unpriced": false}
  ]
}
```

- `issues` holds exactly the page's rows, newest first, so the two files never disagree.
- Each stage is the sum of its priced rows in US dollars, `0` for a stage with no rows. `unpriced` is `true` when any row has no price, so every figure of that issue is a lower bound. The page's `?` and `>` come from the same two facts.
- Dollars are rounded to the cent, as the page shows them, so floating-point sums don't leak digits like `4.119999999999999`.
- `fx` is the path of the `fx.sh` that wrote the file, so the widget can run `bash <fx> costs --live` without searching for the plugin.
- `updated_at` is UTC, as GitHub's `closedAt` is.

### `fx costs --live`

```json
[{"issue": 338, "usd": 1.23, "tokens": 1300000, "unpriced": false}]
```

One entry for each `fx/<n>-…` branch with a worktree that has sessions, as `fx:issues`'s `COST` column shows, from the same `cost` per worktree. It reads session records and the price list, which it refreshes at most once a day as `fx:issues` does. Reading only the cached copy would leave every figure unpriced on a machine where nothing else refreshes it, and one fetch a day doesn't slow a 60-second poll. Without `jq` it prints `[]`, so the widget never sees an error.

### Writing the files

`costs()` splits into `write_costs`, which writes `costs.html` and `costs.json` from the list of merged issues, and the rest: posting missing cost comments, the left-off count and opening the browser. `merge()` closes the issue itself after `record_cost`, since GitHub closes it from `Fixes #n` in its own time and a still-open issue would be missing from the list, then lists the merged issues once more and calls `write_costs`, ignoring any failure. Writing both files on merge keeps the page and the JSON in step. `costs.json` is written to a temporary file and moved into place, so the widget never reads half a file.

## Risks / Trade-offs

- One more `gh issue list` per merge, up to 1000 issues with their comments. It keeps the file true to GitHub when changes merge on another machine, at the price of a second or two.
