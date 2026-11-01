## Why

Explore and parents (#145 to #150) are merged, but `docs/concepts.md` still teaches split and `docs/design/README.md` and `CHANGELOG.md` say nothing of the new model. The docs must describe what was built (#151, last step of #140).

## What Changes

- `docs/concepts.md`: add Explore, the explorer, parents, sub-issues, Next and Later, File and triage and the worked-out status. Include the explorer's actions with their item-state rules, taken from `openspec/specs/explore/spec.md` and the merged code, and say fx never triages, queues, proposes or drives a parent.
- `docs/concepts.md`: remove split: the `fx: split` row of the label table (add `fx: parent`), the triager's `split` state and its mention in the factory-writes line, the proposer's split paragraph, the `### Split` section and the triage skill's split bullet. Triage and the proposer say "explore this" instead.
- `docs/design/README.md`: add glossary entries for Explore, explorer, parent, sub-issue, "part of #N", "explore this", File and triage, Next and Later; add a parent in the backlog and reader and the Explore workspace to the layout reference. The keymap gets entries only for keys the merged Explore chat added; its code binds none beyond `Esc` closing the confirm, so the keymap is otherwise left alone.
- `CHANGELOG.md`: under Unreleased, one Added line for Explore and parents and one Changed line for split becoming "explore this", each ending `(#151)`. The per-step lines (#145 to #150) stay; the new lines are short summaries that do not repeat them.

Docs only. No code changes. `docs/design/prototype/*.html` hits for "split" are CSS and code wording and stay.

## Impact

- Affected specs: new `docs` capability.
- Affected files: `docs/concepts.md`, `docs/design/README.md`, `CHANGELOG.md`.
