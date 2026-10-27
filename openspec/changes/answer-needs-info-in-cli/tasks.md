## 1. Prompt

- [ ] 1.1 Add a numbered pick with later to `src/out.rs`, marking the recommended option; test number parsing, rejection of bad input and later.

## 2. Triage flow

- [ ] 2.1 In `triage_one`, on needs info with questions and `offer_propose`, ask each question (pick, or `out::ask` for an open one; a blank line is later), post the answers as one unsigned comment, and triage again; repeat while needs info.
- [ ] 2.2 Test with the scripted agent and fake `gh`: answering posts one comment and re-triages; later posts nothing; no terminal prompts nothing.

## 3. Specs

- [ ] 3.1 Apply the `triage` and `cli` deltas; run `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt`.
