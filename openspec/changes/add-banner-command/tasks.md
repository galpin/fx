## 1. Command

- [ ] 1.1 In `src/out.rs`, add a plain-ASCII cat constant (at most 80 columns wide) and `banner()`, which prints it with `print!`/`println!`, no colour.
- [ ] 1.2 In `src/main.rs`, add `Banner` with a doc comment for `--help` (e.g. "Print an ASCII art cat"), dispatched to `out::banner()`.
- [ ] 1.3 Add `tests/banner.rs` using the sandbox: `fx banner` exits `0`, stdout is non-empty, ASCII only, and no line is over 80 columns; `fx --help` lists `banner`.

## 2. Docs

- [ ] 2.1 In README.md, add `fx banner` to the command table and a `### fx banner` section.
- [ ] 2.2 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
