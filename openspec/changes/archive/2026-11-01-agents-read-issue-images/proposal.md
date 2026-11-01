## Why

Every role gets an issue as text only. A screenshot in a body or comment is a link to a `github.com/user-attachments` or `user-images.githubusercontent.com` URL, so the agent reads the URL and never the picture. README.md and docs/concepts.md say the triager reads attachments and screenshots and reports one it cannot read. The code does neither (#172).

## What Changes

- Before an issue is put in a prompt, factory finds the image links in its body and comments, downloads each one with the `gh` login into a directory outside the repository, and replaces the link in the prompt text with the local path so the agent can open the file. The issue on GitHub is never rewritten.
- A link that cannot be downloaded or is not an image stays as it was, followed by a note that it could not be read, so the agent says so and does not guess what it shows.
- This covers every role that gets the issue text: triager, explorer, proposer, builder, reviewer and verifier, because they share one function.
- Only image links are fetched. Logs and other attachments are out of scope.

## Capabilities

### Modified Capabilities
- `bots`: the issue text a bot is given carries its images as local files.

## Impact

- `src/triage.rs` (`issue_text` and its three callers in `src/triage.rs`, `src/explore.rs`, `src/drive.rs`), `src/gh.rs` (the download), CHANGELOG.md.
- No new dependency: the download runs `curl` with the token from `gh auth token`.
