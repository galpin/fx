<!-- Copied from skills/review-required/SKILL.md in galpin/factory; change both together. -->

# Decide what review a change needs

Give two decisions, each with a reason in one plain sentence. The reasons are shown to the person on the issue, so name what you saw, not a rule.

## `spec`: does it need an OpenSpec proposal?

- **no:** the change leaves every behaviour in `openspec/specs/` as it is. Copy, styling, docs, and small fixes that restore what a spec already says.
- **yes:** the change adds, removes or alters behaviour a spec describes, or adds behaviour that none does and a spec should.
- **n/a:** the repository has no `openspec` folder at its root, so it doesn't use OpenSpec and nothing is proposed. Say `n/a` whatever the change, and still decide `human`.

When you can't tell between `yes` and `no`, say `yes`.

| Change | `spec` |
| --- | --- |
| Fix a typo in an error message | no |
| Change a button's colour or spacing | no |
| Rewrite a README section | no |
| A retry sends twice; make it send once, as the spec already requires | no |
| Add a `--json` flag to a command | yes |
| Change when fx stops for the person | yes |

## `human`: how much human review?

- **none:** a person gains nothing by reading it. The change is small, local and easy to undo, and the checks cover it.
- **merge:** a person should look at the diff before it merges, but not at a design first. Typical: a change that is clear to build but touches shared code, or is wider than one concern.
- **full:** a person should see the design before it is built and the diff before it merges. Typical: new behaviour with choices in it, a change to how fx or its data works, anything hard to undo.

When you can't tell, pick the higher.

| Change | `human` |
| --- | --- |
| Fix a typo | none |
| Restyle one component | none |
| Fix an off-by-one in one function, with a test | none |
| Rename a function used across modules | merge |
| Change how a setting is read | merge |
| Add a new event type to the log | full |
| Change what a stop decides | full |

## Triage and review

- **Triage** has no diff. Judge from the issue and the code it points at.
- **The reviewer** judges again against the diff. Raise `human` when the diff is riskier than the issue let on. Never lower it: a lower value than triage gave is ignored.
- factory raises `human` to at least `merge` itself for changes to `openspec/specs`, dependencies, `.github`, auth, or a very wide diff. Don't try to guess those; give your own reading.
