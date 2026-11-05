# Design language — fx ui

Shadcn components, Catppuccin colours (Latte light, Mocha dark), calm by default. The prototype in `prototype/` is the reference implementation (read-only; `prototype/README.md` says how to read it). Tokens live in `ui/src/styles/tokens.css`.

## Principles

1. **Calm by default.** Nothing moves unless something just happened, or an agent needs you.
2. **One meaning per treatment.** Each colour, fill and motion means one thing everywhere.
3. **Form shows state, motion marks events.**
4. **Exits mirror entrances.** Anything that animates in animates out the same way, reversed.
5. **Simple first.** Fewer controls, fewer words, fewer states.

## Tokens

Defined once in `tokens.css` (`:root` = Latte, `.dark` = Mocha). Names follow shadcn so its components work unchanged. Never write a raw colour, shadow or easing anywhere else.

| Token | Latte | Mocha | Use |
|---|---|---|---|
| `--background` | `#e6e9ef` | `#181825` | App background (Mantle) |
| `--foreground` | `#4c4f69` | `#cdd6f4` | Text, icons, progress (Text) |
| `--card` | `#eff1f5` | `#1e1e2e` | Panels, reader, workspace (Base) |
| `--popover` | `#eff1f5` | `#313244` | Raised: menus, selected rows |
| `--muted` | `#dce0e8` | `#313244` | Hover, selection fill, rails |
| `--muted-foreground` | `#5c5f77` | `#a6adc8` | Secondary text |
| `--border` | `#ccd0da` | `#313244` | Dividers |
| `--input` | `#bcc0cc` | `#45475a` | Control outlines, floating surfaces, switch track |
| `--primary` | `#4c4f69` | `#cdd6f4` | Primary action fill only |
| `--primary-foreground` | `#eff1f5` | `#1e1e2e` | Text on primary |
| `--ring` | `#7287fd` | `#b4befe` | Focus ring (Lavender) |
| `--signal` | `#fe640b` | `#fab387` | Needs you (Peach). Dots, rings, borders. **Never text.** |
| `--signal-soft` | Peach 14% | Peach 16% | Needs-you badge fill |
| `--working` | `#179299` | `#94e2d5` | An agent is working on the change (Teal). Floor swarms and trails, status dots, the Running row's current-stage segment. |
| `--floor` | `#dce0e8` | `#11111b` | The agents floor surface |
| `--code`, `--code-foreground` | Crust / Text | Crust / Text | Code blocks, terminal |
| `--diff-add`, `--diff-add-foreground` | Green tint / Green | Green tint / Green | Added lines, `+` |
| `--diff-del`, `--diff-del-foreground` | Red tint / Red | Red tint / Red | Removed lines, `−` |
| `--shadow-sm` | | | Floating groups and the floor's Running card |
| `--shadow-lg` | | | Floating panels and dialogs (agent panel, workspace, Activity, command bar, popover) |
| `--scrim` | Crust 40% | Crust 70% | The dark wash behind the command bar, the Terminal modal and confirmations |

Label tones (tinted chip, foreground text): bug Red, feature Blue, chore Overlay 2, good first issue Green, needs info Yellow, p1 Mauve. Area labels are outlined.

## Colour rules

- **Primary fill** = the main action in its area. Never a label, never a selection.
- **Selection** = muted fill plus a foreground or input outline.
- **Signal** = needs you, only. Dots, rings, borders, the floor pulse. Never text, and never the mark, which uses only `--foreground`.
- Red belongs to diffs and bug labels only.
- **Working** = an agent is working on the change, only. Floor swarms and trails, status dots, the Running row's current-stage segment, and a running sub-issue in a parent (mark, dot, bar segment).

## Type

Instrument Sans for UI, JetBrains Mono for code, issue numbers, paths and branch names only.

| Size | Use |
|---|---|
| 20 | Page title (issue title) |
| 16 | Panel title (agent panel, Activity, Terminal), workspace title |
| 14 | Body, buttons, headings inside an issue body |
| 13 | Section heading (Backlog, Running, Queue), semibold; dense UI, rows |
| 12 | Meta, counts, labels |

Weights 400, 500, 600 only. Counts use tabular numerals.

## Shape and space

- 4px grid: 4, 8, 12, 16, 20, 24, 32, 40. Compact controls (badges, tabs, list rows, buttons) may also use 2, 6, 10 and 14. `just design-check` enforces the grid but not the compact-control limit.
- Allowed off-grid values, each for one job: 1 (inline code), 3 (a group's inset, mono numbers' optical offset), 5 (count badge), 13 and 17 (padding after a 3px selection border, so the text lands on 16 or 20), 11 (the title editor's negative margin, so its text sits where the title's was), 26 (a button inside a 32px group).
- The page gutter is 16px. The floating groups, the backlog, the Running/Queue panel and the right-hand column sit 16px from the page's edges, and the backlog's text starts 16px from its edge. The reader has 24px side padding inside its centred column.
- There is no header. The mark and switch sit 16px from the top left, the floor's camera 16px from the bottom left, both 32px tall. The Backlog heading and the floor's Running card start 64px from the top, under them; the reader, the Running column and the right-hand column (agent panel, Activity) start 16px from the top. Explore, the workspace and the Terminal are centred dialogs, up to 1280 × 860 with at least 64px of page around them. Explore and the Terminal fade and scale in from 98% over the UI duration while the dim fades in.
- **Groups** share one style: `--card` fill, `--input` border, radius 8, 3px inset, `--shadow-sm`, 26px buttons with 14px icons. The selected option inside a group is `--muted` with an `--input` inset outline.
- Radius 6 (chips, small controls), 8 (buttons, inputs), 12 (panels); pills only for counts and chips.
- Controls are 32px: icon, compact and text buttons alike, with 12px side padding on text buttons. Inside a group, 26px. Nothing is smaller than 24px.
- Panel, workspace, Explore, Terminal and Activity headers are 40px, with 26px icon buttons like the groups'; their tab rows are 36px. Cards have 16px side padding and 12px top and bottom, and sit 12px apart. Dialogs are a centred card: `--card`, `--input` border, radius 12, `--shadow-lg`, 20px padding, title and one line, actions on the right.
- Borders: `--input` on controls and floating surfaces, `--border` for dividers.
- Icons: Lucide only, 14px, stroke 2. Status dots 8px.

## Motion

One timebase of 120ms.

| Step | Duration | Easing | Use |
|---|---|---|---|
| Micro | 120ms | ease | Hover, press |
| UI | 240ms | `cubic-bezier(.2,.8,.2,1)` | Panels, rows, switches, bars |
| Spatial | 360ms | `cubic-bezier(.65,0,.35,1)` | Activity slide, agent panel ⇄ workspace |
| Scene | 480ms | same as spatial | Issues ⇄ Agents |

- Exits are the entrance keyframes played in reverse. Spatial curves are symmetric, so reverse is exact.
- Five things move at rest. "Needs you" pulses every 2.2s. The Agents tab's particles loop on a beat (see Floating groups). In the Running list, a change an agent is working on shows its current-stage segment as a faint Teal track. A solid Teal band sweeps across it left to right every 1920ms (four scene steps). Under reduced motion the band is gone and the track stays. The mark is an isometric cube of three faces. Every 40s each face moves 2px away from the centre and shrinks to 80%, then returns, over 960ms (two scene steps). Moving the pointer onto the mark plays the same motion. A swarm an agent is working on is Teal with a stronger glow, turns at 2.8 times the base speed, and swells twice as fast and twice as far. Swarms of stopped or failed changes turn at 40% of the base speed, their particles at 45% opacity.
- Reduced motion: no movement; state changes instantly.

## Glossary (enforced)

| Term | Meaning | Never say |
|---|---|---|
| Issues | The view for reading and queueing issues | |
| Agents | The view with the floor | Floor (in UI), Board, Pipeline |
| Add | File an idea as an issue and triage it (`fx add`, the command bar) | Create, New idea |
| Backlog | Every open issue, with where it stands | |
| Queue | Ordered issues waiting for an agent | Up next, On deck |
| Running | Issues an agent is working on | In progress |
| Planning, Coding, Testing, Review | Stage names (real ones come from the CLI) | |
| Has a question | Agent is blocked on you | Blocked, Waiting on your answer |
| Ready for review | PR/change ready, tests pass | PR ready |
| Needs you | Has a question or Ready for review | |
| Paused | Stopped by you | |
| Merged | Approved and merged | |
| Explore | The chat for talking a parent or an idea through and breaking it down (the Explore button, the Explore workspace) | Plan |
| Explorer | The read-only bot in the Explore chat. Shown as "explorer · model · cost" | Assistant, AI |
| Parent | An issue that was explored and is labelled `fx: parent`. Shown as a `parent` chip | Epic, Umbrella |
| Sub-issue | An issue filed from a parent's breakdown. In lists it is "part of #N" | Child, Task |
| part of #N | Muted text on a sub-issue's row in the backlog, Running and Queue, naming its parent | Child of, Under |
| explore this | What triage and the proposer say when an issue is too big for one change | Break up |
| File and triage | The button that files Next drafts as sub-issues and triages them. Reads "File and triage N issues" | Create, Submit |
| Next | The drafts to file now, in order | Now, Sprint |
| Later | Lines kept in the parent for after Next | Someday |
| Review needed | The `spec` and `human` decision for a change, with a reason for each and any floors, in muted text in the Issues reader and under a Running row | Approval level, Risk |
| Agent limit | How many run at once | Concurrency (in UI) |

Copy is short, sentence case, no exclamation marks, never explains the UI to the user.

## Keymap

`1` Issues · `2` Agents · `J`/`K` next/previous issue · `Q` queue · `A` activity · `⌘K` or `N` command bar · `E` open/close workspace · `Ctrl` `` ` `` terminal, also while the terminal has focus · `Esc` close the top layer · terminal: `↑`/`↓` history, `Ctrl L` clear. Single-key shortcuts never fire while typing; `⌘K` and `Ctrl` chords do.

## Layout reference

- **Floating groups:** no header. Top left: the mark, the Issues/Agents switch (a particle mark after Agents while any change is running), then a + button that opens the command bar (`N`). Clicking the mark opens the project menu 64px from the top: the repo and `branch · path`; Terminal (``⌃` ``, a dot while the shell has output not yet seen), Activity (`A`, a count of new events), the theme toggle; Open on GitHub. The menu is 320px wide on Agents, over the Running card, which fades out while it is open, and 268px on Issues, inside the Backlog column. The mark has no dot, and stirs on a new event. The Agents tab's particle mark is a 20px canvas with one particle per running change, at least 3, repeating the changes' kinds: Teal (`--working`) for a change an agent works on, orange (`--signal`) for one that needs you. The beat is 4.8s while any agent works, with or without a change that needs you. Each beat the particles spiral in from a ring of about 5px over 45%, hold gathered to 62%, then spiral out with a gentle swirl; needs-you particles use a tighter lane at 0.75 of the radius. The cluster does not turn while it holds, and each particle trails about 3 fading positions. When no agent works and a change needs you, the particles rest on the needs-you lane: evenly spaced at 0.75 of the ring radius (about 3.75px), the first at the top, as dots of about 1.4px, with no swirl, spin, movement or tails and nothing at the centre. Only their opacity pulses, every 2.2s, like "Needs you". With nothing running it is absent; under reduced motion the particles rest gathered with no tails, or on the lane at full opacity when no agent works and a change needs you; it stops drawing while the page is hidden. The tab's aria-label counts changes needing you and agents working.
- **Dimming:** layers in the centre darken the whole page, groups included, with `--scrim`: the command bar, Explore, the workspace, the Terminal and confirmations. They take the keyboard, and a click on the dim closes them. Layers in the right-hand column (agent panel, Activity) never dim, so the floor and the needs-you pulse stay visible.
- **Issues view:** backlog list, its header the title and count over a row of two equal buttons, New issue and Explore · reader, a centred 760px column (title and its action, labels, then a thread of description card, comment cards and composer) · Running/Queue panel. Under Running and Queue the panel has an Exploring section, "Nothing exploring." when no chat is open, else a row per chat with `#N` when it has an issue, its title or "New exploration", a muted line with the unfiled drafts ("3 drafts", when any), a thin Teal sweeping bar while the explorer replies, and the cost. A row opens that chat's dialog.
- **Parent in the backlog:** the list stays flat. A parent's row ends with `merged/total`, counting sub-issues and Later lines; a sub-issue's row says "part of #N" in muted text. Running and Queue rows of a sub-issue say it too. A parent never appears under Needs you.
- **Parent reader:** the same column as an issue, with a `parent` chip beside the kind chip and Explore as its one action. Under the title: a bar with one segment per sub-issue and Later line (merged filled, running teal, queued outlined, waiting a thin outline, Later dashed), then the status line with "$N.NN so far". Then cards for Outcome and Decided, Sub-issues (number, title, stage, a teal dot while running) and Later.
- **Explore workspace:** a centred dialog over the darkened Issues view, like the workspace, with a 40px header: issue link, title, "Exploring", "explorer · model · $cost", Hide and Close. Hide, `Esc` and a click on the dim close the dialog without asking and keep the chat, listed under Exploring; Close discards it. File and triage N issues (N the Next drafts; disabled while the explorer replies) is a full-width button at the foot of the Breakdown panel, beside the drafts it files. Closing with unfiled drafts asks first; hiding never does. Tabs Chat · Outline · Terminal. Chat is the conversation, in a centred 680px column, beside the Breakdown panel, and the reader behind the dialog is hidden; Outline holds Outcome and Decided; Terminal is the project shell. In the chat, an explorer message lists its actions (added, removed, moved, edited) and any refused with the reason. The Breakdown panel has Next, numbered, with drafts dashed and the item just changed marked; filed sub-issues with their state, "edited" for a pending edit and struck through for a pending removal; then Later, numbered on from Next. Started from an idea, it has no issue link and its title is the explorer's proposed title, or "New exploration" until there is one; the first File and triage creates the parent, and the header then shows it as for any parent. Closing it before then, once you have written in it, asks "Discard this exploration?".
- **Agents view:** floor canvas · Running/Queue card under the left group (same component as in Issues, queue collapsed) · camera group at the bottom left (angled/overhead icons). With nothing running or queued, the floor shows "Queue an issue to start an agent." and a Go to Issues button.
- **Agent panel:** 360px, in the right-hand column, header row 40px identical to the workspace header (issue link, open-workspace, close), then title, status, stages, latest message, then the stop's actions. At a question its action is Answer, which opens the workspace on the Question tab.
- **Workspace:** opens from the panel's open-workspace button by growing out of the panel into a centred dialog while the floor darkens, and shrinks back into the panel on collapse; header with issue link, title, status, change summary, back-to-panel, close; the main action (Approve, Merge, Go on, Answer or Resume) at the right of a footer row under the tab content, level with Explore's File and triage, with a link to the pull request (PR-152) beside it when there is one; tabs Question (only while the change has a question; first, selected, signal dot; the question, options as selectable rows with the recommended one chosen, a text box and Answer, in a centred 680px column) · Spec (file list, then the document in a centred 680px column) · Changes · Terminal. At a question the footer's action is Answer, which selects the Question tab and hides while it shows.
- **Terminal:** the project shell as a modal card centred over a darkened page on every view, the same size as Explore and the workspace, with a header and a close button. It floats over the view without resizing it. Closing it keeps the shell running. `Esc` closes it, also while the shell has focus.
- **Command bar:** opened with `⌘K` or `N`, or the + button after the switch, a 560px card at the top centre over a dimmed page. One field; with text, a selected row "Add ‘…’ ↵" and a row "Explore ‘…’". Enter adds the idea, clears the field and keeps the bar open; `Esc` closes it. Under the rows, the issues added since it opened: number and title, "Triaging…" until the verdict lands, then the triager's title with its kind and stage labels. The list lives only in the page. Choosing "Explore ‘…’" closes the bar and opens Explore on that idea.
- **Activity:** a 340px card in the right-hand column, sliding in from the right over the view. It and the agent panel share the column: opening one closes the other.

## Behaviour at scale

- Up to 5 running agents: titles under every swarm. Above 5: issue number only, title on hover, focus, or needs-you.
- Floor rows compress as agents are added; past about 12, default to overhead.
- The agent list is the accessible source of truth; the canvas is `aria-hidden`.

## Easter egg (do not document in the UI)

The floor's particles can form a sleeping rainbow cat in the Catppuccin accents. It never appears by itself. `z z z` or a triple-click on empty floor summons or dismisses it. Clicking the cat pets it: a pink heart (max three) and a short purr.
