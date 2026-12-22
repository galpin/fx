# fx

fx is a plugin for Claude Code and Codex that works through a repository's GitHub issues with coding agents, each change in its own git worktree, optionally in its own herdr tab. [README.md](README.md) says what fx does and how to install it. Where the code and the README disagree, fix one of them in the same change.

## Layout

- `.claude-plugin/marketplace.json`: the marketplace, listing fx. People install the pstack and ponytail plugins it uses from their own marketplaces.
- `plugin/.claude-plugin/plugin.json` and `plugin/.codex-plugin/plugin.json`: the plugin's manifests for Claude Code and Codex.
- `plugin/skills/<action>/SKILL.md`: one skill per action, invoked as `/fx:<action>` or `$fx:<action>`. Instructions for agents fx starts live in a skill's `references/`: the change agent's in `go/references/change.md`, the reviewer's in `review/references/reviewing.md`.
- `plugin/herdr/`: fx's herdr layout (`layouts/fx.json`), its `fx-stack` mod and its `keys.json` section, which `fx.sh herdr install` copies into herdr's folder. Run `herdr-app check plugin/herdr/mods/fx-stack` after changing the mod.
- `plugin/scripts/fx.sh`: every step that is the same every time, run by the skills with bash. It sources `plugin/scripts/cost.sh`, which works out what an issue cost.
- `package.json`: points [pi](https://pi.dev) at `plugin/skills`, so `pi install git:github.com/galpin/fx` loads fx's skills.
- `.claude/skills/release/SKILL.md`: `/release`, which tags a version of fx and creates its GitHub release.
- `docs/workflow-light.svg` and `docs/workflow-dark.svg`: the README's picture, drawn by `docs/workflow.py`. Change the script, not the SVGs, then run `python3 docs/workflow.py docs`.

## Stack

- The script is bash, run by Git Bash on Windows, so it uses only `git`, `gh` and, in herdr, `hc`, plus coreutils. `jq` is optional. Nothing to build.
- GitHub only through `gh`. Git only through `git`. Agents are started through herdr-core's `hc`, or by printing the command for the person.
- A skill's frontmatter stays portable: `name` and `description` for both agents; Claude Code's extras (`allowed-tools`, `argument-hint`) are ignored by Codex.

## Commands

```sh
bash tests/fx.test.sh             # fx.sh against fake gh, hc and agents; a name filters: bash tests/fx.test.sh merge
shellcheck -x -S warning plugin/scripts/fx.sh plugin/scripts/cost.sh tests/*.sh tests/fakes/* tests/sandbox/setup.sh plugin/evals/*/scaffold.sh
bash tests/evals.sh --tag trigger # evals: real agents, on your account; --tag triage or change, or --case review-planted-bug or triage-screenshot (below)
claude plugin validate ./plugin   # the plugin's manifest and skills
claude plugin validate .          # the marketplace
claude --plugin-dir ./plugin      # try the plugin from this checkout
```

CI runs all but the evals, and the tests on Linux, macOS (with its bash 3.2) and Windows (Git Bash).

The evals in `plugin/evals/` check what needs a model: that each request reaches the right skill, that triage writes fx's format faithfully, that the change agent merges only when the person asks, and that the review finds a planted bug, comment and filler prose without editing. They cost a few cents a run; run them after changing a skill's description or instructions. The review case needs the shell, which Claude Code only grants inside its sandbox: `bash tests/evals.sh --case review-planted-bug --allow-tools "Bash(git *)" "Bash(python3 *)"`, with `bubblewrap` and `socat` installed on Linux. So does the screenshot case, which checks that triage tries to download an issue's screenshot and, since `gh` isn't logged in inside the sandbox, says it couldn't see it without guessing: `bash tests/evals.sh --case triage-screenshot --allow-tools Bash`.

Before calling a change to fx ready, try it end to end in a sandbox repository: [tests/sandbox/README.md](tests/sandbox/README.md). The script must stay within bash 3.2: no associative arrays, no empty arrays expanded under `set -u`, no replacements inside double quotes.

## How we work

- **OpenSpec** for changes to what fx does: propose under `openspec/changes/<name>/`, implement, then archive. A fix that restores documented behaviour, docs and copy need none.
- **Conventional Commits** for every commit: `feat`, `fix`, `refactor`, `docs`, `test`, `chore`, with a scope when one fits, such as `feat(plugin)`.
- **Changelog.** A change people who use fx would notice adds one line to `Unreleased` in [CHANGELOG.md](CHANGELOG.md), under Added, Changed, Fixed or Removed.
- **Before a change is committed,** run pstack's `no-comments` and `unslop` over its diff, and ponytail's `ponytail-review`, and act on what they find.

## Code

- The smallest code that does the whole job. No options, layers or abstractions nobody asked for.
- Comments only for a why the code can't show.
- Errors carry what the person should do next.
- Every non-trivial branch of `fx.sh` gets a test in `tests/fx.test.sh`.
- The script must work in Git Bash on Windows, in WSL, and on macOS and Linux. Paths handed to Windows programs go through `native`; commands printed for a person are quoted for the shell they'll paste into.
- Instructions for agents are plain prose, for both Claude Code and Codex: no Claude-only templating in a skill's body beyond `${CLAUDE_PLUGIN_ROOT}`, which each skill explains.
