## Context

`costs()` in `plugin/scripts/cost.sh` writes the page with one jq program over each merged issue's `.cost`, the JSON array from its cost comment. Every entry has a `model`. The page's CSS right-aligns every cell after the first, for the dollar figures.

## Decisions

- **Last column, after Total.** The dollar columns stay together, and the totals row needs only one empty cell at its end. Placing it after Change would put a text column between the title and the figures and change the alignment rules of every column after it.
- **`[.cost[].model] | unique | join(", ")`, escaped with `@html`.** `unique` sorts and removes repeats. Model names come from session records on someone's machine, so they are escaped like the title.
- **Left-aligned.** A CSS rule for the last cell of the header and of each body row overrides the right alignment meant for figures.

## Risks / Trade-offs

- [A long list of models widens the table] → Changes use one to three models in practice; the cell wraps like any other.
- [#328 changes `cost()` in the same file] → Different function; whichever merges second rebases.
