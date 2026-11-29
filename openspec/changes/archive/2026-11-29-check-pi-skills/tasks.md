## 1. Check pi

- [x] 1.1 In `plugin/scripts/fx.sh`, add `pi` to `skill_dirs` (`$root/.pi/skills`, `$root/.agents/skills`, `~/.pi/agent/skills`, `~/.agents/skills`) and `plugin_dirs` (`~/.pi/agent/git`, `~/.pi/agent/npm`), add it to the agents `check` looks for, reword the none-on-PATH line, and name pi in the `.agents/skills` verify hint.
- [x] 1.2 Add `tests/fakes/pi` and `check` tests in `tests/fx.test.sh`: pi with pstack and ponytail packages but no OpenSpec, OpenSpec in `.pi/skills`, no pi column without pi on PATH, all columns with none on PATH, and the verify hint.

## 2. Docs

- [x] 2.1 Name pi in `plugin/skills/check/SKILL.md`'s description and body, drop the README's line about the gap, and add a CHANGELOG line under Added.
- [x] 2.2 Run the tests, shellcheck and `claude plugin validate ./plugin`.
