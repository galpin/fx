## Decisions

- One shared function, `remove(ctx, n)`, holds the rule: refuse if `log::live(&ctx.log.events(n)?)` with the same message the unqueue route uses, clear the phase label if set, then `gh.close(n)`. The CLI wraps it with a confirmation (`out::choose`, like `drive::drop`, and refuses off a terminal); the API route calls it directly because the page confirms first.
- `gh.close` runs `gh issue close <n> --reason "not planned"` through the existing private `issue` helper.
- UI: a quiet outline "Remove" button in the reader's action row, shown on open issues without a live change. Clicking it swaps in the inline "Remove this issue?" confirmation used by the agent panel's Drop. After success the page reloads issues like other actions do, so the issue leaves the open list. Check `design-language` before building.
- The fake `gh` handles `issue close` by setting `state` to `closed`.
- A merged change's issue counts as not live, as `log::live` already decides.
