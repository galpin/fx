## Decisions

- **Status text** comes from `parent::status(subs, later.len(), false)` and its `Display`, with no second formatter. `exploring` is false here; the chat arrives with #149.
- **Sub-issue `state`** follows `parent::status`: merged (label or closed with a Merged event), running (live change), queued (`fx: queued`), else waiting. A sub-issue closed without merging has no state and is left out of `subIssues`, as it is left out of the counts. `phase` is `Issue::phase().map(Phase::name)`.
- **Unparsed body**: if `parent::parse` fails, the parent is still listed with an empty outcome, empty `decided` and no `later`.
- **`usd`** sums `ctx.log.costs()` for the parent and every sub-issue in `subIssues`.
- **`partOf`** is set only on open issues that are sub-issues of a parent in the same listing. Sub-issues that are parents themselves are not special-cased.
- **Running and Queue rows**: `/api/runs` is unchanged. `App.tsx` builds a `partOf` map from the issues it already holds and passes it to `Running`, as it does `titles`.
- Events for the status reuse the map from `issues::events_by_issue`; sub-issue events missing from it count as empty.
