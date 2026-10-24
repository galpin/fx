## Decisions

- **Flag name `--closed`**, a boolean on `fx issues` only. Showing open and closed together is out of scope, so no value is taken.
- **`Gh::list` takes the state.** `issues::untriaged` keeps passing open, so `fx triage --all` is unchanged by construction. The 200-issue notice names the state it listed.
- **Closed date.** `closedAt` is requested from `gh` only for the closed list and read into an optional field on `Issue`. Other reads of issues are unchanged.
- **Ordering.** `gh issue list` orders by creation date, not closing date, so rows are sorted by `closedAt` descending after the fetch. With more than 200 closed issues, the window is the 200 most recently created ones; the 200 limit is kept as the issue asks.
- **No status for closed rows.** The closed path skips the open-issue standing logic, so a closed issue never shows an action. A leftover stage label such as `merged` still shows in the STAGE column.
- **No new column.** The table keeps its five columns; ordering carries "recently".
