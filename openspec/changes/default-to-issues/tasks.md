## 1. Default command

- [ ] 1.1 In `src/main.rs`, make `Cli::command` an `Option<Command>` and run `Command::Issues` when it is `None`; leave `arg_required_else_help` off. Note in the `about` text that bare `fx` lists issues.
- [ ] 1.2 In `tests/foundation.rs`, add a test that `fx` with no arguments prints the same as `fx issues`, and that `fx --help` still lists the subcommands.

## 2. Docs

- [ ] 2.1 In README.md and docs/concepts.md, say that bare `fx` lists issues, where they describe `fx issues` or the command list.
- [ ] 2.2 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
