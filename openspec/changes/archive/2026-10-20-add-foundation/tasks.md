## 1. Crate

- [x] 1.1 Cargo crate with the `fx` binary, pinned dependencies, and the justfile
- [x] 1.2 `clap` commands: `init`, `issues`, `triage`, `shape`, `build [--yolo]`, `merge`, `drop`, `settings`

## 2. Foundation

- [x] 2.1 `home`: `~/.factory` (or `FACTORY_HOME`), the project's directory, worktree, transcript and lock paths
- [x] 2.2 `repo`: the repository root and its GitHub `owner/name` from `origin`
- [x] 2.3 `settings`: defaults, the three files, layering, unknown keys as errors
- [x] 2.4 `log`: events, append under lock, fold per project; the ledger beside it
- [x] 2.5 `gh`: issue list and view, body edit, comment, labels, assignee, label creation
- [x] 2.6 `git`: run git in a directory and return its output
- [x] 2.7 `out`: styles, prompts with choices, terminal detection
- [x] 2.8 The change lock and Ctrl-C handling

## 3. Commands

- [x] 3.1 `fx settings`
- [x] 3.2 `fx issues`

## 4. Tests

- [x] 4.1 Fake `gh` and scripted ACP agent as examples
- [x] 4.2 Tests for settings layering, the log fold, the ledger, label edits and `fx issues` ordering
