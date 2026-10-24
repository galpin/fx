## Why

The page shows the repo name in its header but gives no way to reach the repository on GitHub. Issue #73 asks for that link, and the header is shared by every view.

## What Changes

- The repo name in the header becomes a link to the repository's page. It opens in a new tab and the new page gets no handle on the factory tab.
- A repo on github.com links to `https://github.com/<owner>/<name>`. A repo on another host, such as GitHub Enterprise, links to `https://<host>/<owner>/<name>`.
- The link has a visible focus ring and an accessible name that says it opens GitHub. It uses the existing tokens, so it fits Latte and Mocha.
- When the repo name is empty or has an unexpected shape, the header shows it as plain text, as it does today.

No backend change, no new header controls, no links to issues, pull requests or branches.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ui`: adds the header repo link requirement.

## Impact

- `ui/src/components/Header.tsx`: render the repo name as a link.
- `ui/src/lib/repo.ts` and `ui/src/lib/repo.test.ts`: new, build the URL and test it.
- `ui/src/stories/Panels.stories.tsx`: a header story for a repo on another host.
