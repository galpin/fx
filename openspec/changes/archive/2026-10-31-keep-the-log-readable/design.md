## Strict reports, lenient records

The log and `accept` share the report types, so strictness moves from the types to the parse in `accept<T: Report>`. Reports that are never logged (`Propose`, `Step`, `Review`, `Message`, `Checks`, `Found`) keep `deny_unknown_fields`, but `Step` and `Review` embed `Finding` and `Resolution`, so a type-level check on them no longer covers the nested fields. The check must therefore be recursive and generic over `T`.

Chosen: parse with `serde_ignored` and reject if any path was ignored, with the same message as today (serde's `unknown field `x`, expected one of ...`; the builder lists the ignored path and keeps the text of the error otherwise). The builder must first test that it reports unknown keys inside the internally tagged `Resolution` and `LeadCall` (serde buffers those). If it does not, drop the dependency and use the fallback: derive `Serialize` on the report types, serialize the parsed report to a `Value`, and fail on any key of the input that is missing from it, recursively. Either way the check lives in `accept` only. `src/explore.rs` parses its own actions block, which the log never stores, and stays as is.

## Reading old values

`read_verdict` stays, reduced to the `split` to `explore` mapping on the raw value, following `read_role`. `#[serde(alias = "split")]` on `Triage::Explore` would be shorter, but it would also accept a bot writing `split`. `sub_issues` needs no code once `Verdict` is lenient.

## Fixtures

The reporter's real log is at `~/.factory/` and is the seed: one line per distinct (type, field set), oldest first, long strings shortened, project text replaced with placeholders. Each file starts with a comment line saying lines are only appended. `read_lines` skips only empty lines, so the test strips lines starting with `#`; or, if a comment line cannot be made to pass through `Log`, the test copies the fixture without them into a temp home. The test lives in `src/log.rs` (the crate is a binary, so `tests/` cannot reach `Log`) and loads the files with `include_str!`.

Built: `serde_ignored` did not report unknown keys inside the internally tagged `Resolution`, so `accept` uses the `Serialize` key-comparison fallback.
