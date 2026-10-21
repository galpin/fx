## 1. Fetch the URL

- [x] 1.1 Add `url: String` to `Issue` in `src/gh.rs` and `url` to `FIELDS`; fix any `Issue` JSON fixtures that now lack it

## 2. Print it

- [x] 2.1 Add `link(issue: &Issue) -> String` in `src/triage.rs` and print it with `out::detail` right after the `out::done`/`out::waiting` line in `triage()`
- [x] 2.2 Add a unit test: an `Issue` deserialized from JSON with a `url` gives a `link` containing that URL
- [x] 2.3 Note the link in the README's triage output section
- [x] 2.4 Run `cargo test`
