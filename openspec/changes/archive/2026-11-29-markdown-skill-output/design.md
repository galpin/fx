## Context

`fx.sh issues` and `fx.sh check` print column-aligned text, and their skills say to show it as it is. The issue's last answer asks for Markdown and tables where they fit, without prescribing each response's layout, and leaves the choice of whether the script or the agent writes the Markdown to this proposal.

## Goals / Non-Goals

**Goals:** Markdown responses from every skill; tables as Markdown tables; full titles in `fx:issues`.

**Non-Goals:** a fixed layout per skill; changing what any command reports.

## Decisions

- **The agent writes the Markdown; the script keeps its aligned text.** The skills already sit between the script and the person, and asking them for Markdown is a few words per skill. Having `fx.sh` print Markdown tables instead would be read by the person only through the agent anyway, would need pipes in titles escaped, and would make the script's output harder to read when run by hand. Alternative considered: `fx.sh` prints Markdown tables; rejected for those reasons and because the person withdrew that answer.
- **TITLE moves to the last column of `fx.sh issues`, untruncated, and NEXT is padded to a fixed width.** With full titles in the middle, a long title would run into NEXT and make the row hard to split; last, it can be any length.
- **Commands to paste stay in code blocks.** A Markdown rendering of a command could change its quoting; the person needs it exactly as printed.

## Risks / Trade-offs

- [The agent misreads a column when reformatting] → columns other than TITLE are fixed width and TITLE is last, so each row splits cleanly.
