## Context

`triage::issue_text` builds the issue text for the triager, explorer and every `drive` role. ACP prompts here are plain text, and agents can open files, so a local path is enough for them to see an image.

## Decisions

- **Local files, not ACP image blocks.** This keeps the prompt as one string and works for every role and agent with no change to the ACP client.
- **Files live in `<project dir>/images/<issue>/`**, named by a hash of the URL, so they stay out of the worktree and cannot be committed. A file already there is reused.
- **Rewrite in the prompt only.** `issue_text` stays pure. A new function in `src/triage.rs` takes the `Ctx` and the issue, downloads, and swaps links for paths in the text. Triage writes `issue.body` back to GitHub, so the stored body must not change.
- **Auth.** Private attachment URLs need a token. Run `gh auth token` and pass it to `curl` through its config on stdin, never on the command line. The builder must check this against a real private-repo attachment and fix the fetch if GitHub wants a different header or redirect handling.
- **Image test.** Fetch only links in markdown `![](url)` or HTML `<img src="url">` form on the two hosts above. Keep the file only if its first bytes are PNG, JPEG, GIF or WebP.
- **Failure is soft.** A failed download leaves the link and appends ` (image could not be read: <reason>)`. It never fails the run.
- **Why not skip the extra network calls.** They happen only when an issue holds an image link.
