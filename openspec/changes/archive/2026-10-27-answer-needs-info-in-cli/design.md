## Decisions

- **Numbered pick in `out`.** `out::choose` picks by first letter, which fails when options share one. A new helper takes the question, its options and the recommended one, lists them as `1.`..`n.` with `(recommended)` and `[l]ater`, and returns an answer, later, or None when nobody can be asked. It honours `can_ask`, the prompt lock and the issue tag like `choose`. An open question uses `out::ask`, worded "blank for later"; a blank line means later.
- **Unsigned comment.** The answers comment omits `SIGNED`, so `triage::basis` and `issue_text` count it as the person's words on the next triage.
- **Loop in `triage_one`.** After `triage::triage` returns NeedsInfo with questions, ask, post, triage again, repeat while the verdict is needs info and the person answers. Later, end of input or no terminal exits the loop. The offer to start applies to the final verdict as it does now.
- **Single issue only,** like "Start it now?": `triage_one` already knows via `offer_propose`.
- Under unattended mode (`FACTORY_YES`), `can_ask` is true; the helper picks the recommended option, else the first, and an open question answers with an empty line which counts as later, so an unattended run never posts an empty answer.
