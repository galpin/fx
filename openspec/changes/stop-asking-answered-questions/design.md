## Decision: the page triages again, the answers route does not

The page posts the answers, then posts to the existing triage route through the same `triage` handler the Triage action uses. This reuses the `triaging` state, the running indicator and the error line, and keeps `POST /api/issues/:n/answers` a quick single comment. Triage takes an agent call that can run for minutes, so folding it into the answers route would hold that request open and need its own error handling.

- Cost: if the person closes the page between the two requests, the answers are posted but no triage runs; Triage in the reader still works and the questions remain until then.
- The form is hidden while `triaging` includes the issue, so it cannot be submitted twice against the old questions.
- Considered and dropped: hiding questions once the verdict is stale. It leaves the issue stale until the person triages by hand, which is the step this change removes.
