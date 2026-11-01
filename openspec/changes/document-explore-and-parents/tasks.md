## 1. Concepts

- [ ] 1.1 In `docs/concepts.md`, remove split: the label-table row (add an `fx: parent` row), the `split` state and the "split message" in the factory-writes line, the proposer's split paragraph, the `### Split` section and the triage skill's split bullet (use "explore this" where the triager or proposer still points a person on).
- [ ] 1.2 Add an Explore section after Propose: Explore, explorer, parent, sub-issues, Next and Later, File and triage, worked-out status, the explorer's actions with their item-state rules, and that fx never triages, queues, proposes or drives a parent. Read it from `openspec/specs/{explore,parent}/spec.md` and `src/`, not the issues.
- [ ] 1.3 Add the explorer to the roles table if the code lists it.

## 2. Design

- [ ] 2.1 In `docs/design/README.md`, add the eight glossary entries.
- [ ] 2.2 Add a parent in the backlog and reader and the Explore workspace to the layout reference.
- [ ] 2.3 Check `ui/src` for keys the Explore chat added; add them to the keymap, or leave it unchanged if none.

## 3. Changelog

- [ ] 3.1 Add the Added and Changed lines to `CHANGELOG.md` under Unreleased, each ending `(#151)`, short, per the unslop skill.

## 4. Check

- [ ] 4.1 Run `grep -rn -i split docs/ --include=*.md` and confirm nothing about splitting issues remains; run the unslop skill over the prose.
