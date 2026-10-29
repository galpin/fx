## 1. Test the repeat at Approve?

- [ ] 1.1 In `tests/change.rs`, add a test beside the Merge? one: `fx go 12` typing `o\nl\n` runs `pr view <url> --repo test/app --web` once, prints `Approve?` twice and adds no event type to the log
- [ ] 1.2 Run `cargo test` and `cargo clippy -- -D warnings`
