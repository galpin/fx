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
| `--shadow-sm` | | | Selected state of segmented toggles |
| `--shadow-lg` | | | Floating panels (agent panel, workspace) |

Label tones (tinted chip, foreground text): bug Red, feature Blue, chore Overlay 2, good first issue Green, needs info Yellow, p1 Mauve. Area labels are outlined.

## Colour rules

- **Primary fill** = the main action in its area. Never a label, never a selection.
- **Selection** = muted fill plus a foreground or input outline.
- **Signal** = needs you, only. Dots, rings, borders, the floor pulse. Never text, and never the header mark, which uses only `--foreground`.
- Red belongs to diffs and bug labels only.
- **Working** = an agent is working on the change, only. Floor swarms and trails, status dots, the Running row's current-stage segment, and a running sub-issue in a parent (mark, dot, bar segment).

## Type

Instrument Sans for UI, JetBrains Mono for code, issue numbers, paths and branch names only.

| Size | Use |
|---|---|
| 24 | Page title (issue title) |
| 20 | Panel title |
| 16 | Section heading (Backlog, Running, Queue, Activity), workspace title |
| 14 | Body, buttons |
| 13 | Dense UI, rows |
| 12 | Meta, counts, labels |

Weights 400, 500, 600 only. Counts use tabular numerals.

## Shape and space

- 4px grid: 4, 8, 12, 16, 20, 24, 32, 40. Compact controls (badges, tabs, list rows, buttons) may also use 2, 6, 10 and 14. `just design-check` enforces the grid but not the compact-control limit.
- Allowed off-grid values, each for one job: 1 (inline code), 3 (segmented-control inset, mono numbers' optical offset), 5 (count badge), 13 and 17 (padding after a 3px selection border, so the text lands on 16 or 20), 11 (the title editor's negative margin, so its text sits where the title's was).
- The page gutter is 20px. The header, the backlog, the Running/Queue panel and the Activity panel put their first text 20px from their edge. On the Agents view the floating Running/Queue card and the camera toggle sit 20px from the floor's edges. The reader has 40px side padding inside its centred column.
- The Backlog and Running headings and the reader's first line all start 20px below the header.
- Radius 6 (chips, small controls), 8 (buttons, inputs), 12 (panels); pills only for counts and chips.
- Controls are 32px (icon and compact) or 36px (text buttons, header).
- Borders: `--input` on controls and floating surfaces, `--border` for dividers.
- Icons: Lucide only, 14px in 32px controls, 16px in 36px controls, stroke 2. Status dots 8px.

## Motion

One timebase of 120ms.

| Step | Duration | Easing | Use |
|---|---|---|---|
| Micro | 120ms | ease | Hover, press |
| UI | 240ms | `cubic-bezier(.2,.8,.2,1)` | Panels, rows, switches, bars |
| Spatial | 360ms | `cubic-bezier(.65,0,.35,1)` | Workspace morph and dismiss, activity width |
| Scene | 480ms | same as spatial | Issues ⇄ Agents |

- Exits are the entrance keyframes played in reverse. Spatial curves are symmetric, so reverse is exact.
- Four things move at rest. "Needs you" pulses every 2.2s. In the Running list, a change an agent is working on shows its current-stage segment as a faint Teal track. A solid Teal band sweeps across it left to right every 1920ms (four scene steps). Under reduced motion the band is gone and the track stays. The header mark is an isometric cube of three faces. Every 40s each face moves 2px away from the centre and shrinks to 80%, then returns, over 960ms (two scene steps). Moving the pointer onto the mark or repo name plays the same motion. A swarm an agent is working on is Teal with a stronger glow, turns at 2.8 times the base speed, and swells twice as fast and twice as far. Swarms of stopped or failed changes turn at 40% of the base speed, their particles at 45% opacity.
- Reduced motion: no movement; state changes instantly.

## Glossary (enforced)

| Term | Meaning | Never say |
|---|---|---|
| Issues | The view for reading and queueing issues | |
| Agents | The view with the floor | Floor (in UI), Board, Pipeline |
| Add | File an idea as an issue and triage it (`fx add`, the add bar) | Create, New idea |
| Backlog | Open issues not yet queued | |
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
| Agent limit | How many run at once | Concurrency (in UI) |

Copy is short, sentence case, no exclamation marks, never explains the UI to the user.

## Keymap

`1` Issues · `2` Agents · `J`/`K` next/previous issue · `Q` queue · `A` activity · `N` add bar · `⌘K` reserved for the command bar, opens nothing yet · `E` open/close workspace · `Ctrl` `` ` `` terminal, also while the terminal has focus · `Esc` close the top layer · terminal: `↑`/`↓` history, `Ctrl L` clear. Shortcuts never fire while typing.

## Layout reference

- **Header:** repo name · Issues/Agents segmented switch (needs-you badge on Agents) · spacer · add button (**+**, opens the add bar) · terminal toggle (a foreground dot while the shell has output not yet seen) · theme toggle · activity toggle (icons).
- **Issues view:** backlog list, its header the title and count over a row of two equal buttons, New issue and Explore · reader, a centred 760px column (title and its action, labels, then a thread of description card, comment cards and composer) · Running/Queue panel.
- **Parent in the backlog:** the list stays flat. A parent's row ends with `merged/total`, counting sub-issues and Later lines; a sub-issue's row says "part of #N" in muted text. Running and Queue rows of a sub-issue say it too. A parent never appears under Needs you.
- **Parent reader:** the same column as an issue, with a `parent` chip beside the kind chip and Explore as its one action. Under the title: a bar with one segment per sub-issue and Later line (merged filled, running teal, queued outlined, waiting a thin outline, Later dashed), then the status line with "$N.NN so far". Then cards for Outcome and Decided, Sub-issues (number, title, stage, a teal dot while running) and Later.
- **Explore workspace:** a card over the Issues view, inset like the terminal, with a 56px header: issue link, title, "Exploring", "explorer · model · $cost", File and triage N issues (N the Next drafts; disabled while the explorer replies) and close. Closing with unfiled drafts asks first. Tabs Chat · Outline · Terminal. Chat is the conversation beside the Breakdown panel; Outline holds Outcome and Decided; Terminal is the project shell. In the chat, an explorer message lists its actions (added, removed, moved, edited) and any refused with the reason. The Breakdown panel has Next, numbered, with drafts dashed and the item just changed marked; filed sub-issues with their state, "edited" for a pending edit and struck through for a pending removal; then Later, numbered on from Next. Started from an idea, it has no issue link and its title is the explorer's proposed title, or "New exploration" until there is one; the first File and triage creates the parent, and the header then shows it as for any parent. Closing it before then, once you have written in it, asks "Discard this exploration?".
- **Agents view:** floor canvas · Running/Queue panel (same component as in Issues, queue collapsed) · view toggle (angled/overhead icons). With nothing running or queued, the floor shows "Queue an issue to start an agent." and a Go to Issues button.
- **Agent panel:** 360px, header row 56px identical to the workspace header (issue link, open-workspace, close), then title, status, stages, latest message, then the stop's actions. At a question its action is Answer, which opens the workspace on the Question tab.
- **Workspace:** morphs out of the panel; header with issue link, title, status, change summary, approve when ready, back-to-panel, close; tabs Question (only while the change has a question; first, selected, signal dot; the question, options as selectable rows with the recommended one chosen, a text box and Answer, in a centred 680px column) · Spec (file list, then the document in a centred 680px column) · Changes · Terminal. At a question the header's action is Answer, which selects the Question tab and hides while it shows.
- **Terminal:** the project shell as a modal card like the agent panel, centred over the floor on every view at the size of the open workspace, with a header and a close button. It floats over the view without resizing it. Closing it keeps the shell running. `Esc` closes it, also while the shell has focus.
- **Add bar:** a card over either view, top centre, 640px. One field with an Add chip (a command bar without the chip is reserved); Enter adds the idea, clears the field and keeps the bar open; `Esc` closes it. Under the field, the issues added since it opened: number and title, "Triaging…" until the verdict lands, then the triager's title with its kind and stage labels. The list lives only in the page. While the field has text, a row "Explore ‘…’" under it closes the bar and opens Explore on that idea.
- **Activity:** docked right, 340px, slides over the content below 1100px.

## Behaviour at scale

- Up to 5 running agents: titles under every swarm. Above 5: issue number only, title on hover, focus, or needs-you.
- Floor rows compress as agents are added; past about 12, default to overhead.
- The agent list is the accessible source of truth; the canvas is `aria-hidden`.

## Easter egg (do not document in the UI)

The floor's particles can form a sleeping rainbow cat in the Catppuccin accents. It never appears by itself. `z z z` or a triple-click on empty floor summons or dismisses it. Clicking the cat pets it: a pink heart (max three) and a short purr.
