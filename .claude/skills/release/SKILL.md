---
name: release
description: Release fx. Moves the changelog's Unreleased entries under a version, sets that version in the plugin's manifests, tags it, pushes, and creates the GitHub release. Use when the person asks to release, cut or ship a version of fx.
argument-hint: "[version]"
---

# Release fx

Stop and tell the person if any step fails. Don't retry it with `--force`.

## 1. Check the checkout

- It is on `main`, with no uncommitted changes.
- After `git fetch origin`, `main` matches `origin/main`.
- `## Unreleased` in `CHANGELOG.md` has at least one entry.

## 2. Tidy the changelog

Run pstack's `unslop` over the entries under `## Unreleased` only. Keep every fact and the Added, Changed, Fixed and Removed headings. Leave released sections alone.

## 3. Pick the version

If the person gave a version, use it. If there is no `v*` tag yet, propose the version in `plugin/.claude-plugin/plugin.json` as it stands. Otherwise, propose the next [semantic version](https://semver.org/) after the latest `v*` tag:

- A Removed entry, or anything that breaks how people use fx, bumps the major version, or the minor version while it is `0.x`.
- An Added entry bumps the minor version.
- Changed and Fixed entries alone bump the patch version.

Show the person the version and the tidied entries, and wait for them to approve it.

## 4. Pin it

- In `CHANGELOG.md`, rename `## Unreleased` to `## <version> - <today, YYYY-MM-DD>`, and add an empty `## Unreleased` above it.
- Set `"version"` to `<version>` in `plugin/.claude-plugin/plugin.json` and `plugin/.codex-plugin/plugin.json`.

```bash
claude plugin validate ./plugin
git commit -am "chore(release): <version>"
```

## 5. Tag and push

```bash
git tag -a v<version> -m "fx <version>"
git push --atomic origin main v<version>
```

## 6. Create the GitHub release

Write the new version's section of `CHANGELOG.md` to a temporary file, without its `##` heading, then:

```bash
gh release create v<version> --title "fx <version>" --notes-file <file> --verify-tag
```

Give the person the release's link.
