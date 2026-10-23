## Context

Triage found the rename sites. Three things in them are not mechanical: the label on GitHub, the settings key, and the event log.

## Decisions

**Label rename in init.** `Missing::find` gets a `rename` list of `(old, new)` pairs, from a table of one entry: `fx: shaping` to `fx: proposing`. A pair is listed when the old label exists and the new one does not, compared ignoring case. The new label is then not listed as missing. A new `Gh::rename_label` runs `gh label edit <old> --name <new> --repo <repo>`. The rename sits behind the existing confirmation, and the prompt and the summary line count the renames next to the creations. GitHub keeps a renamed label on the issues that carry it, so no issue is edited.

When both labels exist, init leaves the old one alone and creates nothing. Issues still carrying the old label stay on it and fall out of their stage. The person deletes or moves that label by hand. This case is a guess; it only arises when someone created `fx: proposing` themselves.

**Settings.** Nothing to build. `roles` is a map keyed by the `Role` enum and the structs deny unknown fields, so serde already rejects `shaper` and lists the expected variants. Once the variant is `Proposer` the message names `proposer`. A test pins that. No alias for `shaper`, since the issue wants an error.

**Event log.** `events.jsonl` and `costs.jsonl` are never edited, and `read_lines` fails the whole read on a line it cannot parse. A log with old lines would then break every command for that project. So:

- `Event::Proposed` and `Stage::Propose` take `#[serde(alias = "shaped")]` and `#[serde(alias = "shape")]`.
- `Role` cannot take an alias for `shaper`, since settings parses `Role` too and must refuse it. The two log fields of type `Role` (`AttemptStarted.role`, `Cost.role`) use a small `deserialize_with` function that maps `shaper` to `proposer` before parsing.
- Writing always uses the new names.

A test reads a log line of each old form. This is the one fact the change is safe on for existing projects; it is proven by that test, which runs the real parser.

**UI.** `Next::name` sends `shape` as a step and a lane to the page, and the event stream sends `type: "shaped"`. The page's lane list, lane names, event switch and the "doing" label change with them, and `ui/dist` is rebuilt, since it is committed. The server's old-log aliases mean the page never sees an old name.

**Wording.** "Ready to shape" in the triage comment becomes "ready to propose". The brief `shaper.md` is renamed with `git mv`.

## Risks

- A missed `shape` string compiles and passes but names the old stage. The last task greps for it and lists every allowed hit.
- Settings files that already say `shaper` stop loading. That is asked for, and the error says what to write instead.

OpenSpec matches a modified requirement's scenarios by title, so three scenario titles keep the old word: "Moving from shaping to proposed" (github), "Shaped" and "GitHub out of reach while shaping" (merge), and "Shape now" (triage). Their steps use the new words. The build leaves those titles; they are headings, not behaviour.
