## Why

Some fx skills tell the agent to show the script's column-aligned output as it is, in a code block, so the person reads plain text where a Markdown table would do, and `fx:issues` cuts titles at 40 characters.

## What Changes

- Every fx skill responds in Markdown, with a table for output that is a table. The skills ask for this without prescribing each response's layout.
- `fx:issues` and `fx:check` (and `fx:init`, which runs `check`) no longer say to show the script's output as it is or in a code block; they say to show it in Markdown, with its table as a Markdown table.
- `fx.sh issues` prints full titles. TITLE becomes its last column so a long title can't push NEXT out of line.
- Commands for the person to paste, from `fx:go` and `fx:review` outside herdr, stay in code blocks, exactly as printed.

## Capabilities

### New Capabilities
- `skill-output`: how fx's skills show their results to the person: Markdown, tables for tabular output, full issue titles, and pasteable commands in code blocks.

### Modified Capabilities

## Impact

- `plugin/skills/issues/SKILL.md`, `plugin/skills/check/SKILL.md`, `plugin/skills/init/SKILL.md`; the other skills are reviewed and changed only where they ask for plain text.
- `plugin/scripts/fx.sh` `issues`: column order and no title truncation.
- `tests/fx.test.sh`: a test that a long title is shown in full.
- `CHANGELOG.md`: one line under Changed.
