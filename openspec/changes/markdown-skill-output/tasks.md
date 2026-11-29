## 1. Script

- [ ] 1.1 In `fx.sh issues`, stop cutting titles and make TITLE the last column, after a fixed-width NEXT; verify with a new test in `tests/fx.test.sh` that a title over 40 characters is printed in full, and that `bash tests/fx.test.sh issues` passes.

## 2. Skills

- [ ] 2.1 In `plugin/skills/issues/SKILL.md`, `check/SKILL.md` and `init/SKILL.md`, replace "as it is" and "in a code block" with showing the output in Markdown, its table as a Markdown table; verify by reading each.
- [ ] 2.2 Review every other skill's response instructions and ask for Markdown where they show the person results, keeping `go` and `review`'s pasteable commands in code blocks; verify with `grep -n "code block\|as it is\|as they are" plugin/skills/*/SKILL.md`.
- [ ] 2.3 Run `bash tests/evals.sh --tag trigger` if skill descriptions changed, else note none did.

## 3. Wrap up

- [ ] 3.1 Add a line under Changed in `CHANGELOG.md`, and check the README for anything that describes the output's format.
- [ ] 3.2 Run `bash tests/fx.test.sh`, shellcheck and `claude plugin validate ./plugin`; all pass.
- [ ] 3.3 Try `fx:issues` and `fx:check` in the sandbox repository from `tests/sandbox/README.md` and confirm the agent shows Markdown tables with full titles.
