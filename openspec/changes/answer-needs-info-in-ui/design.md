## Decisions

- **Server builds the comment.** The page sends only the answers, in question order. The server pairs them with the stored questions, so the CLI and the UI write the same `**Answers**` comment, and a stale page cannot post answers for questions triage has since replaced: the count must match or the route refuses.
- **Questions ride on the issue list.** `list` already reads the log events per issue; it adds the latest `Triaged` verdict's questions when `phase` is needs info. No new GET route.
- **Unsigned.** As in the terminal flow, the comment omits the factory signature so the next triage counts it as the person's words.
- **No auto re-triage.** Submitting only comments; the Triage button already exists. The needs-info label stays until that triage replaces it.
- **Open questions.** A question with no options shows a text box; Submit stays disabled until every question is answered.
