## 1. Scoring returns the change

- [ ] 1.1 Make `score::score` return each score with its issue and the change's events; update `report` and its tests, which must not change behaviour.

## 2. The replay

- [ ] 2.1 Add `src/replay.rs`: pick covered changes, build each attempt's inputs (issue text, proposal at `head`, diff and floors), skipping an attempt whose `head` cannot be read with a warning.
- [ ] 2.2 Add the prompt template and run it per attempt through `first_model` and `acp::converse` as a `Review`, writing nothing to the log or ledger.
- [ ] 2.3 Fold attempts into the strictest verdict and classify against the score (false safe, disagreement, agreement); unit-test the fold and the classification over the score table, `spec`, and the not-covered cases.
- [ ] 2.4 Print the disagreements, the example rows and the totals as the cli spec says.

## 3. The command

- [ ] 3.1 Add `GateCommand::Replay` in `src/main.rs` and route it; test with a scripted agent and a fake `gh` that a false safe is marked and the log is unchanged.

## 4. Docs

- [ ] 4.1 Add the CHANGELOG line (#244), mention the command wherever the README or `docs/concepts.md` lists `fx gate report`, and run the repo's pre-commit review skills.
