## 1. The URL

- [x] 1.1 Add `repoUrl(repo)` in `ui/src/lib/repo.ts` as in design.md, and `ui/src/lib/repo.test.ts` covering a github.com repo, a three-segment host, an empty string and a one-segment string. Run `just ui-test`.

## 2. The link

- [x] 2.1 In `ui/src/components/Header.tsx` render the repo name as the link described in design.md when `repoUrl` returns a URL, and as the current span otherwise. Read `docs/design/README.md` first and use only existing tokens.
- [x] 2.2 In `ui/src/stories/Panels.stories.tsx` add a header story for `git.example.com/acme/widgets` next to the existing `galpin/factory` ones. Check both themes in `just ui-gallery`, tab to the link to see the focus ring, and click it to see a new tab open.

## 3. Check

- [x] 3.1 Run `just design-check`, `just ui-test` and `openspec validate link-repo-in-header --strict`.
