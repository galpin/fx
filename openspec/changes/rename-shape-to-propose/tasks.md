## 1. The log still reads old lines

- [x] 1.1 Add a test in `src/log.rs` that parses an event with type `shaped`, an attempt with stage `shape` and role `shaper`, and a cost line with the same stage and role. It uses the new type names, so it compiles after 2.1 and passes then.

## 2. Rename in the code

- [x] 2.1 `src/report.rs`, `src/log.rs`: `Role::Proposer`, `Stage::Propose`, `reports::Propose`, `Event::Proposed`, with the serde aliases and the `shaper` mapping for the two log role fields from the design. `cargo build` fails only where users still say the old names.
- [x] 2.2 `src/gh.rs`: `Phase::Proposing`, label `fx: proposing`, same colour. `src/change.rs`: `Next::Propose`, with step and lane `propose`. `cargo test --lib` passes.
- [x] 2.3 `src/drive.rs`, `src/skills.rs`, `src/bot.rs`, `src/init.rs`, `src/triage.rs`, `src/merge.rs`: the const, messages, verb `proposing`, skill list, the verify-skill hint, "ready to propose", and the comment. `git mv briefs/proposer.md` from `briefs/shaper.md` and fix its text. `cargo build` and `cargo clippy -- -D warnings` pass.
- [x] 2.4 `briefs/triager.md` and `skills/triage-issue/SKILL.md`: say proposer. Leave the other bundled skills alone.

## 3. Settings and labels

- [x] 3.1 `src/settings.rs`: a test that a file with a `shaper` role key fails to load and the error contains `proposer`. If the message does not name it, wrap the error until it does.
- [x] 3.2 `src/gh.rs`: `Gh::rename_label`. `examples/fake_gh.rs`: support `label edit <old> --name <new>`, failing when the old label is missing or the new one exists, and renaming the label on every issue that carries it in the store.
- [x] 3.3 `src/init.rs`: the rename list from the design, counted in the prompt and the summary. Unit tests: old only renames and creates nothing for the new label; both exist leaves both; neither creates `fx: proposing`.
- [x] 3.4 `tests/init.rs`: a sandbox run with `fx: shaping` in the store and on an issue, answering yes. Afterwards the store has `fx: proposing` and not `fx: shaping`, and the issue carries `fx: proposing`.

## 4. Tests, examples, UI

- [x] 4.1 `tests/change.rs`, `tests/triage.rs`, `tests/ui.rs`, `tests/sandbox/mod.rs`, `examples/eval.rs`, `evals/`: new names and event, label and stage strings. `cargo test` passes.
- [x] 4.2 `ui/src`: lane `propose` and its name, event `proposed`, and the "doing" label. Run `just ui-test`, then `just ui` to rebuild `ui/dist`, and `just design-check`.

## 5. Docs and specs

- [x] 5.1 README.md and docs/concepts.md: the chain, the stage section, the status and label table, the roles table, the cost and resume wording. Leave the verb "shape" alone and `fx shape` for #18.
- [x] 5.2 Sweep: `grep -rniE 'shap(e|ing|er)'` over `src briefs skills/triage-issue tests examples evals README.md docs/concepts.md openspec/specs ui/src`. Every hit is the plain verb, `fx shape`, the old-name aliases, or the old-name tests. Then `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`.
