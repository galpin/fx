## Why

When factory asks for a confirmation it prints the pull request's link, but the person must copy it to a browser to read the pull request before answering (#29).

## What Changes

- `Merge?`, `Approve?` and the checkpoint `Go on?` offer `[o]pen` as the second choice, after yes: `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`.
- Choosing `o` opens the change's pull request in the default browser with `gh`, then asks the same question again. The change's state is untouched and nothing is logged.
- When the change has no pull request link, `open` is not offered and the prompt reads as it does today.
- If `gh` cannot open the pull request, factory says so and asks again.
- The README and the OpenSpec specs quote the new prompts.
- Not changed: `fx init`'s `Merge? [y]es / [l]ater`, the lead's questions, and `fx open` for issues.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `merge`: `Merge?` gains `[o]pen`, and a new requirement defines `open` at all three confirmations.
- `change`: `Approve?` gains `[o]pen`.

## Impact

- `src/gh.rs`: open a pull request in the browser.
- `src/drive.rs`, `src/merge.rs`: one shared helper that adds and handles `open`; the three prompts use it.
- `examples/fake_gh.rs`, `tests/change.rs`: the fake `gh` accepts `pr view <url> --web`; tests cover choosing `o` and then answering.
- `README.md`, `openspec/specs`: the quoted prompts.
