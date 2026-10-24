## Decisions

- **Reuse `Log::costs()`.** It already returns this project's attempt lines and drops estimate lines, so no parsing is added.
- **Order by `at`, stable.** The ledger is appended in time order, but sorting by `at` makes newest-last certain when processes append concurrently.
- **Plain aligned text through `out::row`-style padding.** Columns: `#`, `ATTEMPT`, `STAGE`, `ROLE`, `MODEL`, `TIER`, `COST`, `SECS`, `OUTCOME`. Stage, role, tier and outcome print as the lowercase names the ledger holds. Cost prints as `$0.00`, matching `fx issues`. Output reads the same piped.
- **Bold totals, no other colour.** Each total line is bold through `out::total`, which pads like `out::row`. Totals are what a reader scans for, and bold sets them apart without colouring the attempt lines, whose outcomes are not a status a reader acts on.
- **Model column** is as wide as the longest model shown, so no model name is cut short. The other columns keep fixed widths, which the ledger's stage, role, tier and outcome names fit.
- **Grouped by issue.** Attempts are grouped under their issue, issues in number order, so each issue's total sits directly under its attempts. The last line reads `total` in the first column and the sum of all shown `usd` under COST. Seconds are not totalled.
- **Left out on purpose:** the time and `fx` build columns, since the issue lists neither. The ledger still holds them for `jq`.
- **Empty ledger:** prints `No costs recorded` through `out::step` and exits `0`, with no header and no total.
