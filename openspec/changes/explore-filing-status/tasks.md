## 1. Status line

- [x] 1.1 In `Explore.tsx`, replace `.catch(() => {})` in `file` with a status of the error message, and snapshot `state.filed` numbers and the message count on click
- [x] 1.2 When `busy` ends after a click, set the status to the newly filed issues, or to the new "Filing stopped" message
- [x] 1.3 Render the status under the chat log: "Filed N issues" with links, the carry-on-or-close note, or the reason as an alert; clear it on a new click and on Close. Follow the design-language skill

## 2. Tests and docs

- [x] 2.1 In `Explore.test.tsx`, cover a finished filing (message, links, workspace still open), a "Filing stopped" filing and a rejected POST
- [x] 2.2 Add an `Unreleased` Added line to `CHANGELOG.md` ending `(#216)`
- [x] 2.3 Run `just ui-test` and `just design-check`
