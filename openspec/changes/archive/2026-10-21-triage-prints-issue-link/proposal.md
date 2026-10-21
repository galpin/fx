## Why

After `fx triage <n>` finishes, the person has no quick way to open the issue from the terminal. Printing its URL fixes that.

## What Changes

- `fx triage <n>` prints the issue's URL after the verdict line, for every verdict, before any `Shape it now?` prompt.
- The URL is the `url` field `gh issue view` returns, so it is right on hosts other than github.com.
- Other commands are unchanged; no link to the verdict comment or sub-issues.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `triage`: `fx triage` prints the issue's link after its verdict.

## Impact

- `src/gh.rs`: `Issue` gains `url`; `FIELDS` requests it.
- `src/triage.rs`: prints the link after the verdict line, with a unit test.
- `README.md`: the triage output note mentions the link.
