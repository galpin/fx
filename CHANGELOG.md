# Changelog

Notable changes to `fx`, newest first. The layout follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## Unreleased

### Added

- In the web UI, open Explore chats are listed under Exploring in the Issues view's right-hand panel, also after a refresh, and a row opens its chat. The Explore dialog has a Hide button, and Esc or a click on the dim does the same, closing the dialog and keeping the chat; Close still discards it. (#212)
- In the web UI, each sub-issue in a parent's Sub-issues card that is in the backlog is a link that opens it in the Issues view; a merged sub-issue stays plain text. (#257)
- `fx gate report` scores each recorded review gate decision against what you did afterwards (right, false safe or false unsafe) and prints the hit rate and false-safe count for `none`, `merge` and `full`. A revert commit or a `bug` issue that names the change's issue or pull request number within 14 days of the decision counts against it. (#243)
- fx decides for each change whether it needs an OpenSpec proposal (`spec`) and how much human review it needs (`human`), records both with reasons in the event log, and shows them on the issue and in `fx ui`; it still stops for you exactly as before. New settings `limits.files` and `limits.lines` set when a change is at least `merge`. (#242)
- Each propose, build and fix attempt that makes a commit records it as `head` on its `attempt_ended` event and pins it with the local ref `refs/fx/<n>/<attempt>`, so the change can be replayed after `drop` or `merge`; `keepAttempts: false` turns it off. (#240)
- `fx init` offers to write an fx skill to `.claude/skills/fx/` that teaches agents to build with fx, from `fx add` to `fx merge --yes`, and what to leave to you, and adds a two-line pointer to it in `AGENTS.md`. (#235)
- `fx go 12 --approve`, `fx merge 12 --yes` and `fx drop 12 --yes` answer `Approve?`, `Merge?` and the drop question without a terminal, and without a terminal and the flag each command stops, says which flag answers and exits `0`, holding no lock, where `fx drop` used to fail. `fx issues --json` and `fx show 12 --json` print the issues' number, title, kind, phase, whether they need you, cost and pull request as JSON, and `fx show` adds the body and comments. (#234)
- In the web UI, the Spec tab can read the open document aloud with the browser's speech, with Read, Pause, Resume, Stop and Speed controls, and highlights the word being spoken. (#230)
- In the web UI, the browser tab title names the project, as `owner/name - fx`, and stays `fx` until the project loads. (#223)
- In the web UI, an issue with no live change has a Yolo button that builds it now, skipping triage, the proposal and approval, and a yolo change is marked in Issues, Running and the workspace, and its started line in the activity feed says so. (#205)
- In the web UI, the Explore chat says when File and triage has finished, with "Filed N issues", a link to each and a note that the chat can carry on or be closed, and shows the reason when filing stops or is refused. (#216)
- In the Explore chat, the reply box takes several lines: Shift+Enter starts a new line, Enter sends, and the box grows with what you write up to a limit, then scrolls. Pasted line breaks are kept. (#207)
- In the web UI, the Agents tab shows a small particle mark whenever agents are active, Teal for agents working and orange for changes that need you, in place of the count of changes that need you. (#198)
- In the web UI, the issue number on an issue's reader links to the issue on GitHub and opens in a new tab. (#183)
- The issue reader draws a horizontal line between the comment box and the Close button, on an issue that can be closed. (#184)
- The agent panel offers Drop at every stop where a change can be dropped: at Merge, a checkpoint, a waiting question and a change with no stop, as well as at Failed and Approve. It asks "Throw this change away?" first. (#152)
- `fx ui` can start Explore from an idea with no issue, from Explore beside New issue or the add bar's "Explore ‘…’" row. The explorer proposes the parent's title, and the first File and triage creates the parent, labelled `fx: parent`, then files the drafts under it. Closing before that creates nothing on GitHub, and the session's cost is recorded with no issue. (#169)
- Explore, for an issue too big for one change: talk it through in `fx ui` with the explorer, which keeps a breakdown into Next drafts and Later lines. File and triage turns the drafts into sub-issues of the parent and triages them. A parent's status is worked out from its sub-issues, and fx never triages, queues, proposes or drives a parent. (#151)
- File and triage in the Explore chat files the drafts as sub-issues of the parent, writes the outline and Later lines to its body, applies edits and removals to waiting sub-issues and triages each new or edited issue. Sub-issues that are queued, running or merged can't be changed. (#150)
- `fx ui` can talk a parent through in an Explore chat: Explore opens a workspace where you send messages to the explorer, see each reply's added, removed, moved and edited drafts, and watch the breakdown of Next drafts and Later lines change. Closing the chat asks first when drafts are unfiled. File and triage is shown but not yet usable. (#149)
- The explorer, a read-only bot that talks a big issue through with you and keeps a breakdown of it into sub-issues. `fx roles` lists it, `fx ui` runs one session with it per parent for the Explore chat to come, and `fx costs` shows each session as an explore attempt on the parent. Starting Explore on an issue makes it a parent, and is refused while the issue has a change. (#148)
- `fx ui` shows an explored parent in Issues: the backlog stays flat, a sub-issue says which parent it is part of and a parent shows its progress, and its reader shows progress, cost, outline, sub-issues and later lines. Running and Queue rows of a sub-issue say which parent they belong to. (#147)
- `fx init` creates an `fx: parent` label. fx never triages, queues, proposes or drives an issue that carries it, and never proposes an issue that has open sub-issues; `fx go` on a parent names the open sub-issues to run instead. (#145)
- `fx remove <issue>` closes an issue as not planned after you confirm, and the web UI can do the same. It refuses while the issue has a change, so run `fx drop` first, and it takes the issue off the queue. (#119)
- `fx show <issue>` prints an issue's state, body and comments in the terminal. (#127)
- `fx add` with a single idea now asks a needs-info verdict's questions in the terminal, posts your answers as one comment and triages the issue again. Several ideas still file and triage without stopping. (#124)
- `fx add` with a single idea in a terminal now asks `Start it now?` when the idea ends ready, and yes carries on as `fx go`. (#123)

### Changed

- In the web UI, the Agents tab particle mark, when no agent is working and a change needs you, rests one orange particle per change, at least three, evenly spaced on a ring instead of gathered into a smudge at the centre. (#218)
- In the web UI, the Agents tab particle mark rests nearly still when no agent is working and only orange needs-you particles pulse every 2.2s, and it moves more gently while agents work, on a steady 4.8s beat. (#201)
- In the web UI, the Issues backlog keeps queued and running issues, marked with their place in the queue or their stage, instead of hiding them until they finish. (#195)
- In the web UI, the project mark no longer shows a dot for new events or unseen shell output. The project menu opens lower, over the Running card on Agents (which fades while it is open) and inside the Backlog column on Issues. (#193)
- `fx ui` has no top bar. The mark and the Issues/Agents switch float at the top left; Terminal, Activity, the theme, and the repo's name, branch and path are in a menu on the mark; and the add bar is now the command bar, opened with `⌘K`, `N` or the + after the switch. Activity floats on the right, where the agent panel opens, instead of narrowing the page. Explore, the workspace and the terminal open as centred dialogs; they and the command bar darken the page behind them, and the whole page is a step denser. (#143)
- The docs now say explore this where they said split, and no longer list the `fx: split` label. (#151)
- Where triage and the proposer said split, they now say explore this: the issue is labelled `fx: parent` and the comment points to Explore in `fx ui`. fx no longer reads or creates `fx: split`. (#146)
- `fx remove` is now `fx close` (#122)
- In the web UI, the button that closes an issue reads Close and sits at the end of the issue view. It asks you to confirm in a dialog, and Cancel, Esc or a click outside the dialog leaves the issue open. (#131)
- In the web UI, Approve in a maximized Workspace sends the approval and collapses the Workspace at once, as the collapse button does. (#156)

### Fixed

- In the web UI, the agent panel shows its buttons again soon after a stopped change is let go by its process, in place of waiting up to a minute for the next reload. The page reloads every second while a change is held at a stop. (#228)
- Triage no longer stops when the triager writes `"reason": null` for a ready, needs-info or not-planned issue; a null reason is read as no reason. (#220)
- `fx init` renames an old `fx: split` label to `fx: parent`, as it renames `fx: shaping`, so issues that carry it keep their stage, in place of creating an empty `fx: parent` beside it. (#210)
- `fx merge` waits and retries when GitHub refuses a merge while the pull request is still a draft or otherwise not yet settled, so a pull request GitHub later accepts merges without a rerun. A refusal that never settles names the status GitHub last reported. (#191)
- In the web UI's Issues view, the Running and queue sidebar stays in place while a long issue scrolls, as the backlog does, and scrolls within itself when the queue is long. Where the window is too narrow for both to sit beside the issue, the sidebar still sits under it. (#196)
- With no open issues, `fx ui`'s Issues view says "Nothing in the backlog." at the top of the list and leaves the reader empty. (#192)
- In the web UI, an idea added from the add bar shows Triaging… in its issue's reader while the triage runs, in place of Queue and Triage, so it can't be triaged twice. (#186)
- A change whose GitHub issue was deleted and whose worktree was pruned can be dropped, with `fx drop` or Drop in the web UI, and leaves the agent view. Drop no longer reads the issue first, and it skips removing the stage labels from an issue that no longer exists; other label errors still stop it. (#189)
- The workspace's Changes tab no longer turns `fx ui` white for a change with nothing changed yet; it says "Nothing changed yet." (#143)
- On a GitHub Enterprise repository, reading and adding sub-issues no longer fails with a 404, so `fx go` on a parent starts. (#180)
- Agents now see screenshots attached to an issue: factory downloads each image in the body and comments with your `gh` login, and gives the agent the file; one it can't download stays a link marked as unreadable. (#172)
- `fx merge` no longer stops when GitHub refuses a merge it is still checking, however it words the refusal. fx reads the pull request's state, waits about a minute with backoff, and goes back through the rebase and checks once when the base moved. A pull request that needs reviews or checks stops at once and says so. (#162)
- The Workspace terminal no longer cuts off its bottom rows when output scrolls: the terminal is sized to the space it gets and the page is as tall as the visible window. (#167)
- In the Workspace Spec tab the document list and the document body scroll on their own, as the Changes tab's file list and diff do. (#160)
- Every command that reads the event log or cost ledger failed on a log written before explore replaced split. Old verdicts now read, with `split` read as `explore`, and the log ignores unknown fields on the reports it stores, while bot reports with unknown fields are still rejected. (#163)
- A merging change shows as working, not under needs you, and a terminal waiting at **Merge?** reads "waiting in a terminal". A merge that was interrupted shows as stopped, and `fx merge N` carries it on. (#134)
- Answering a needs-info issue's questions in the ui now triages it again, so the question form goes once the answers are in (#137)

### Removed
