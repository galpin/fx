## Context

`tests/sandbox/mod.rs` already builds a repo with a fake `gh` on `PATH`, a `FAKE_GH_STORE` JSON file holding the factory labels, and a `FACTORY_HOME`. The runner needs the same, with real agents instead of the scripted one. Cargo examples can't use `CARGO_BIN_EXE_fx`, so the runner finds `fx` and `fake_gh` beside its own executable in `target/<profile>/`.

## Decisions

- **One sandbox per case**, under the system temp directory: `repo/` (a copy of `project/`, `git init -b main`, origin `https://github.com/test/app.git`, one commit), `home/` (`FACTORY_HOME`, with `~/.factory/settings.jsonc` copied in), `bin/gh` (symlink to `fake_gh`), and `gh.json` (the one issue, number 1, plus the standard label list). The label list is duplicated from the sandbox; sharing it is not worth a refactor.
- **`hidden/` is never in the repo** at any point before grading, so no bot can read it. After `fx shape 1` the runner copies `hidden/` over `repo/` and runs the check command there with `sh -c`.
- **Verdict** is read from the last `triaged` record in `home/events.jsonl` (`verdict.state`). **Final stage** is the issue's `fx:` label in the fake store with the prefix dropped (`needs info`, `merged`, `failed`, ...), or `none` if there is no label. Merged means that label is `fx: merged`; this is the same fact `fx shape` sets after landing on `main`.
- **Pass**: verdict equals `expect`; and, for a case whose expected verdict is `ready`, the final stage is `merged` and the check exits 0. A `needs_info` case passes on the verdict alone, and the runner stops after triage.
- **Errors**: a non-zero exit from `fx` does not abort the run. The row is written from whatever the log shows (`verdict` empty if triage never finished, final stage as the label at that point) with `pass` false. Only failing to set up the sandbox aborts the eval.
- **Cost and seconds**: cost is the sum of `usd` over `costs.jsonl`; seconds is the wall time of the case.
- **`results.tsv`** gets a header on creation, then one row per case: `time`, `commit` (`git rev-parse --short HEAD` of factory, with `-dirty` appended when the tree has changes), `case`, `pass`, `verdict`, `stage`, `usd`, `secs`. Time is Unix seconds, to avoid a date dependency.
- **`case.json`** is `{"title", "body", "expect", "check"}`; `check` is omitted for a case that doesn't merge.
- **`just eval`** runs `cargo build --examples --bin fx` then `cargo run --quiet --example eval -- {{cases}}`. Cases not found under `evals/` are an error that lists the available ones. The runner prints each case's result as it finishes. It exits non-zero if any case fails.
- **Cases**: `reminder-retry` (a Node `sendReminder(user, send)` retried on failure resends after a success on the first attempt; hidden `test.js` run by `node --test`), `slug-max-length` (`slugify(text)` gains an optional `maxLength` that cuts at a word boundary; hidden `test.js`), and `vague` (an issue such as "make it better" that no one could build without asking). Fixtures use only Node's built-in test runner so nothing is installed.

## Risks

- Real agents are not deterministic, so a case can fail for noise. The TSV history is the answer, not any one row.
- A project's own tests may already exist in `project/`; that is fine, `hidden/` only adds to them.
