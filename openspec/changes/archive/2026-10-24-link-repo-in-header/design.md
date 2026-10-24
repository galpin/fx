## Context

`src/project.rs` `repo_from_url` already gives the page `owner/name` for github.com and `host/owner/name` for any other host. `Header` receives it as `repo` and renders it as a span.

## Decisions

- **Build the URL in the page.** A small pure function, `repoUrl(repo)`, in `ui/src/lib/repo.ts`: two segments get `https://github.com/` in front, three segments get `https://`, anything else returns nothing. The alternative is a full URL from the backend, which touches Rust, the API type and the fixtures for the same result. The page already holds the string, so the page builds it.
- **Assumption: https.** A GitHub Enterprise host served over plain http would link to the wrong scheme. `repo_from_url` drops the scheme, so the page cannot know. That case is rare and is left alone.
- **Plain text on a bad shape.** Before the first fetch `repo` can be empty. A link to a made-up address is worse than no link.
- **Markup.** `<a target="_blank" rel="noopener noreferrer">` wrapping the existing mono text, in the place of the span. Its `aria-label` is `Open <repo> on GitHub`, which contains the visible text. Colour stays the foreground token, with an underline on hover and the same focus-visible ring the header buttons use. No icon, so the header layout does not change.
