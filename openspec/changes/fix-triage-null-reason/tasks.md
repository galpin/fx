## 1. Accept a null reason

- [ ] 1.1 In `src/report.rs`, deserialize `Verdict.reason` with a function that maps null to `String::new()`, keeping `#[serde(default)]`
- [ ] 1.2 Add tests in `src/report.rs` that parse a report with `"reason": null` and check the reason is empty; add one in `src/triage.rs` that `check()` rejects `explore` with a null reason
- [ ] 1.3 In `roles/triager.md`, show `reason` as `"<why the issue is too big for one change; only for explore>" | null`
