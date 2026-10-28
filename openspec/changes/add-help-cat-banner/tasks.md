## 1. Banner

- [x] 1.1 Add a `before_help` ASCII cat (each line at most 80 columns) to the `#[command(...)]` on `Cli` in `src/main.rs`
- [x] 1.2 Add a test in `tests/foundation.rs` that `fx --help` and `fx -h` start with the banner, every line is at most 80 columns, and `fx issues --help` does not contain it
- [x] 1.3 Run `cargo test`; `help_still_lists_every_subcommand` and `the_closed_option_is_in_the_help` must still pass
