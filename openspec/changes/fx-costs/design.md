## Decisions

- **Reuse `Log::costs()`.** It already returns this project's attempt lines and drops estimate lines, so no parsing is added.
- **Order by `at`, stable.** The ledger is appended in time order, but sorting by `at` makes newest-last certain when processes append concurrently.
- **Plain aligned text through `out::row`-style padding.** Columns: `#`, `ATTEMPT`, `STAGE`, `ROLE`, `MODEL`, `TIER`, `COST`, `SECS`, `OUTCOME`. Stage, role, tier and outcome print as the lowercase names the ledger holds. Cost prints as `$0.00`, matching `fx issues`. Output has no colour beyond what `out` adds and reads the same piped.
- **Model column** is as wide as the longest model shown, so no model name is cut short. The other columns keep fixed widths, which the ledger's stage, role, tier and outcome names fit.
- **Totals.** Each issue gets one line before the project total, with its number in the first column, `total` in the second and its summed `usd` under COST, ordered by issue number. The last line reads `total` in the first column and the sum of all shown `usd` under COST. Seconds are not totalled.
- **Left out on purpose:** the time and `fx` build columns, since the issue lists neither. The ledger still holds them for `jq`.
- **Empty ledger:** prints `No costs recorded` through `out::step` and exits `0`, with no header and no total.
