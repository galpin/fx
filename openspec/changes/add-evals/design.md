## Decisions

- **The runner is a Cargo example,** `examples/eval.rs`, so it shares the fakes and needs no other language.
- **Each case runs in a fresh temporary directory:** the project copied in and committed, a fake `gh` holding the one issue, and `FACTORY_HOME` pointing at the temp directory with the person's own `settings.jsonc` copied in, so their agents and tiers apply.
- **The flow is `fx triage 1`, then `fx shape 1`, then `fx merge 1`,** with `FACTORY_YES=1`. A case that expects `needs info` stops after triage.
- **Grading** copies the case's `hidden/` files into the merged repository and runs `expect.check`. The hidden files are never in the project the bots see, so they can't be fitted to.
- **Results are appended to `evals/results.tsv`** and committed, so the history shows trends across briefs and skills.
