## 1. Download

- [x] 1.1 In `src/gh.rs`, add a function that fetches a URL to a path with `curl`, the token from `gh auth token` passed on stdin, and removes the file unless it starts like a PNG, JPEG, GIF or WebP. Test with a fake `gh` and `curl`, and the image-or-not check.

## 2. Rewrite

- [x] 2.1 In `src/triage.rs`, add a function that finds markdown and `<img>` links on the two attachment hosts, downloads them to `<project dir>/images/<issue>/`, and returns the text with paths in place of links, or the link plus an unreadable note on failure. Test each case.
- [x] 2.2 Use it in `triage`, in `explore.rs` where the parent is described, and in `Steps::prompt` in `src/drive.rs`. Leave `issue.body` as it is. Test that triage still writes back the original body.

## 3. Docs and check

- [x] 3.1 Add a line under Fixed in CHANGELOG.md ending `(#172)`. Check that the README.md and docs/concepts.md wording about attachments now holds.
- [ ] 3.2 Check once with a real private-repo screenshot (not yet done; needs a person with a private repo), then run `cargo test` and `cargo clippy -- -D warnings`.
