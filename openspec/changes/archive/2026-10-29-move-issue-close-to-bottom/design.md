## Context

The repo has no modal component. `App.tsx` (Terminal) and `AddBar.tsx` hand-build `role="dialog"` sections.

## Decisions

- **Build the dialog in `Reader`, no shared component.** One caller does not justify one. A fixed full-page backdrop (`bg-background/60`-style token, no new colours) holds a centred card in the Terminal dialog's style (`rounded-lg border border-input bg-card shadow-[var(--shadow-lg)]`), `role="dialog"`, `aria-modal="true"`, labelled by its heading. The backdrop blocks the page behind it.
- **Esc and focus.** Esc and a backdrop click cancel. Focus starts on Cancel, the safe action, and returns to the Close button when the dialog closes.
- **Copy.** Heading "Close this issue?", body "It closes on GitHub as not planned.", actions Cancel and Close. Close in the dialog uses the primary button, as the old second Remove did.
- **Failure.** As before, when `onRemove` resolves false the dialog closes and the page shows the error.
- **Placement.** The button sits at the end of the Description and comments section, right-aligned, as a ghost button in muted text like the old Remove. This is the reading of "bottom of the issue view" from triage; the design prototype does not show the button.
