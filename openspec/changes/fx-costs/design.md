## Decisions

- **Reuse `Log::costs()`.** It already returns this project's attempt lines and drops estimate lines, so no parsing is added.
- **Order by `at`, stable.** The ledger is appended in time order, but sorting by `at` makes newest-last certain when processes append concurrently.
- **Plain aligned text through `out::row`-style padding.** Columns: `#`, `ATTEMPT`, `STAGE`, `ROLE`, `MODEL`, `TIER`, `COST`, `SECS`, `OUTCOME`. Stage, role, tier and outcome print as the lowercase names the ledger holds. Cost prints as `$0.00`, matching `fx issues`. Output has no colour beyond what `out` adds and reads the same piped.
- **Total line** reads `total` in the first column and the sum of the shown `usd` under COST. Seconds are not totalled.
- **Left out on purpose:** the time and `fx` build columns, since the issue lists neither. The ledger still holds them for `jq`.
- **Empty ledger:** prints `No costs recorded` through `out::step` and exits `0`, with no header and no total.
