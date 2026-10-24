---
name: design-language
description: Keeps every change to the fx ui front end consistent with its design language (shadcn + Catppuccin Latte/Mocha, calm motion, strict glossary). Use this skill whenever you create, edit or review anything a user sees in the UI — components, styles, Tailwind classes, canvas drawing, animations, icons, copy or labels — and before marking any UI task or OpenSpec change done, even if the change seems small or nobody asked for a design review.
---

# Design language check

The rules live in `docs/design/` (start with `docs/design/README.md` or `handoff.md`) and the tokens in the tokens CSS file named in `check.config.json`. The prototype in `docs/design/prototype/` is the visual reference, and `just ui-gallery` shows the live tokens, controls and views. Add a story in `ui/src/stories/` for each new control or view, using the sample data in `ui/src/lib/fixtures.ts`.

## When working on UI

Before writing UI code, read the relevant section of `docs/design/`. Use tokens and existing components; never invent a colour, size, spacing, radius, shadow, easing or duration.

## Before calling a change done

1. Run the automated check on what you changed:

   ```bash
   node .claude/skills/design-language/scripts/check.mjs --changed
   ```

   Or pass files: `node .claude/skills/design-language/scripts/check.mjs src/components/Header.tsx`. Use `--all` to check the whole front end.

2. Fix every **error**. For each **warning**, either fix it or say in your summary why it is intentional.

3. Walk `references/checklist.md` for the things a script can't judge.

4. Report: the check result, each checklist item you looked at that applies, and anything you deliberately left as is.

## Principles to keep in mind

- Calm by default; motion marks events; only the "needs you" pulse and the Teal work-in-progress sweep loop.
- One meaning per treatment: primary fill = main action, signal = needs you (never text), working (Teal) = an agent is working on it (floor, status dots, Running list), selection = muted fill plus outline.
- Exits mirror entrances; use the 120ms timebase (micro, UI, spatial, scene).
- Keep it simple: fewer controls, fewer words, fewer states.

If a rule gets in the way of a good result, don't silently break it: say so and suggest a change to `docs/design/`.
