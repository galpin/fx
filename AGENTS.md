# factory

factory turns GitHub issues into reviewed, shippable changes. The CLI is `fx`. [README.md](README.md) is the product spec, and [docs/concepts.md](docs/concepts.md) is the model behind it. Where the code and those docs disagree, fix one of them in the same change.

## Stack

- Rust, edition 2024, one binary named `fx`. Performance matters: no async runtime outside the ACP client, no network calls that aren't needed.
- Dependencies are pinned to exact versions (`=x.y.z`). Add one only when it replaces real code.
- Coding agents are reached only over ACP (`agent-client-protocol`). GitHub only through the `gh` CLI. Git only through the `git` CLI.

## Commands

```sh
cargo build                 # debug build
cargo test                  # all tests
cargo clippy -- -D warnings # lint; must be clean
cargo fmt                   # format
just eval [case...]         # real agents on evals/<case>, appends to evals/results.tsv; on demand, costs money
just design-check           # the front end against docs/design; run before any UI change is done
just ui                     # build the page into ui/dist, which fx embeds; cargo build also does this
just ui-dev                 # Vite with hot reload against a running `fx ui --no-open --port 7777`
just ui-test                # the page's unit tests (vitest)
just ui-gallery             # Ladle on localhost:61000, showing the tokens, controls and views with sample data in light and dark
claude plugin validate ./plugin   # the Claude Code and Codex plugin in plugin/; `claude plugin validate .` for its marketplace
```

The page lives under `ui/` (Vite, React, TypeScript, Tailwind, shadcn) and follows `docs/design/`. Its build, `ui/dist/`, is not committed. `build.rs` runs `npm ci` when `ui/node_modules` is missing or older than the lock file and `vite build` when the page's source is newer than `ui/dist` (type errors are left to `just check`), so building `fx` needs Node.js. The first build installs every dev dependency, Ladle's gallery included, since `vite build` needs them too. Cargo rebuilds a deleted `ui/dist` only after the next commit or stage; `just ui` puts it back now.

## How we work

- **OpenSpec for every change**, unless the review gate decided the change needs no spec. Propose under `openspec/changes/<name>/` (proposal, design when needed, tasks, spec deltas), implement, then archive with `openspec archive <name> -y` once merged. The gate's decision is the `spec:` line in the issue's latest fx comment, the review's if there is one, else triage's. `fx show <n> --json` returns the comments. `spec: no` means no spec is needed. In shadow mode, fx does not act on the decision yet, so you follow it yourself.
- **Conventional Commits** for every commit: `feat`, `fix`, `refactor`, `docs`, `test`, `chore`, with a scope when one fits.
- **Changelog.** A user-visible `feat`, `fix` or `perf` change, and any breaking change, adds one line to `Unreleased` in [CHANGELOG.md](CHANGELOG.md), in the same change that is merged. Put the line under Added, Changed, Fixed or Removed, write it for people who use `fx`, and end it with the issue number, such as `(#42)`. `docs`, `test`, `refactor` and `chore` changes need no entry unless they change behaviour.
- **Before a change is committed,** run these pstack skills over its diff and act on what they find:
  - `thermo-nuclear-code-quality-review` for structure and complexity;
  - `ponytail-review` for code that doesn't need to exist;
  - `no-comments` for comments that restate the code;
  - `unslop` for any prose: docs, prompts given to bots, messages shown to people.

## Code

- The smallest code that does the whole job. No options, layers or abstractions nobody asked for.
- Comments only for a why the code can't show.
- Every non-trivial branch, parser or fold gets a small test. Tests use a scripted agent and a fake `gh`, never the network.
- Errors carry what the person should do next.
- Output is plain text with a little colour for status, through `anstream`/`anstyle`. It respects `NO_COLOR` and stays readable when piped.
- `events.jsonl` and `costs.jsonl` are append-only and read back forever. Never remove a field, variant or event type that has been written, or change its type; map old values when reading, and add a line for each new shape to the fixtures in `tests/fixtures/`.
