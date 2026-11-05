## Decisions

- **Yolo is derived, not stored.** `yolo` on a row is the flag of the `Started` event that begins the current change (`log::current(events).first()`), false when there is none. It is the same history `live` is read from, so no new state exists.
- **The route reuses `drive::go`.** `Driver::run(n, job)` already takes any closure; the yolo route passes one that calls `drive::go(ctx, n, false, true, false)`, which holds the live-issue refusal and the lock. The route checks live and parent first, as the queue route does, so the person gets the error in the response rather than in the log.
- **The concurrency limit.** `fx go --yolo` ignores the limit, and so does this route: a person asked for it now. The change still counts in `running()`, so `fill` starts fewer queued issues while it runs. No new setting.
- **Button.** A secondary `Yolo` button after Triage in the reader, shown under the same condition as Queue. No keyboard shortcut. Its title says it skips triage, the proposal and approval.
- **Mark.** One small `yolo` chip, in the style of the existing kind and `parent` chips, shown by a shared component in Issues rows, the reader, Running rows, the agent panel and the workspace header. Follow the design-language skill for tokens and copy.
