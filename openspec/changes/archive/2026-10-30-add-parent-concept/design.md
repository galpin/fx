## Decisions

- **Parent wins over every other stage label.** `Issue::phase()` returns the first match in `Phase::ALL`, so `Parent` goes first. An issue labelled both parent and queued resolves to parent, so `Driver::fill` skips it without a special case.
- **Setting a stage label already removes other `fx:` stage labels** (`gh.rs`, `label`). `Parent` joins that set, so it replaces any other stage. Nothing in this change sets it; "never changes" and "never needs you" are contracts for later steps.
- **Shared guard.** One helper in `parent.rs`, `refuse(issue, subs)`, builds the message ("#N is a parent; explore it instead", or for `fx go`, naming the open sub-issues to queue, e.g. `fx go 145 146`). Callers pass what they have.
- **Triage** checks the label right after `gh.view` and returns early, before the bot runs. It does not call `sub_issues` (an extra network call for every issue).
- **Queue API** views the issue and bails on the label. The CLI has no queue command today (`grep queue src/main.rs` finds none), so only the API is guarded; the PR says so.
- **`fx go`** checks in `go_all` for each issue, before the single-issue early return. It calls `sub_issues` only for labelled parents, to name them.
- **Proposer** calls `Gh::sub_issues` before `Steps::propose` runs and stops if any is open, whatever the labels. This is the one guard that costs a call for ordinary issues; it is needed because an issue can gain sub-issues without the label.
- **`status`** is pure: `status(sub_issues: &[(Issue, bool live)] ...)`. The caller works out `live` with `log::live` per sub-issue; "merged" is `fx: merged` or closed-and-merged (state from the issue). `Exploring` takes an `exploring: bool` that nothing sets yet.
- **Body format** reuses `triage::canonical`, `ORIGINAL` and `TITLE` (made `pub(crate)`) so the Original issue section is kept the same way. `parse` reads `Outcome`, `Decided` and `Later` (`title — note`, note optional).
