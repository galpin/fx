## 1. Crate

- [ ] 1.1 Cargo crate with the `fx` binary, pinned dependencies, and the justfile
- [ ] 1.2 `clap` commands: `init`, `issues`, `triage`, `shape`, `build [--yolo]`, `merge`, `drop`, `settings`

## 2. Foundation

- [ ] 2.1 `home`: `~/.factory` (or `FACTORY_HOME`), the project's directory, worktree, transcript and lock paths
- [ ] 2.2 `repo`: the repository root and its GitHub `owner/name` from `origin`
- [ ] 2.3 `settings`: defaults, the three files, layering, unknown keys as errors
- [ ] 2.4 `log`: events, append under lock, fold per project; the ledger beside it
- [ ] 2.5 `gh`: issue list and view, body edit, comment, labels, assignee, label creation
- [ ] 2.6 `git`: run git in a directory and return its output
- [ ] 2.7 `out`: styles, prompts with choices, terminal detection
- [ ] 2.8 The change lock and Ctrl-C handling

## 3. Commands

- [ ] 3.1 `fx settings`
- [ ] 3.2 `fx issues`

## 4. Tests

- [ ] 4.1 Fake `gh` and scripted ACP agent as examples
- [ ] 4.2 Tests for settings layering, the log fold, the ledger, label edits and `fx issues` ordering
