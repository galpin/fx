# Kickoff prompt for Claude Code

In Claude Code at the repo root, say: "Read `docs/ui-kickoff/KICKOFF.md` and follow the prompt in it." (Or paste everything below the line.)

---

We're building a local web UI for this CLI, launched with `fx ui`. The Rust binary must start a local web server, open the app in the browser, and serve everything from that single executable. The UI design is finished as a prototype; the job now is to map it onto this codebase and rebuild it properly through OpenSpec changes.

**Overriding principle: keep everything as simple as possible.** One binary, one localhost server, one single-page app, the fewest endpoints that work, no new services, no databases, no clever abstractions. If a feature needs something complicated, propose the simplest version and flag the rest as later.

The kickoff bundle is at `docs/ui-kickoff/`. Read it before anything else:

- `docs/ui-kickoff/README.md`
- `docs/ui-kickoff/design/handoff.md` — the design language
- `docs/ui-kickoff/design/feature-inventory.md` — every prototype feature with a tag and open questions
- `docs/ui-kickoff/design/architecture.md` — a proposed architecture to validate, not a decision
- `docs/ui-kickoff/design/openspec-plan.md` — the proposed change order and proposal conventions
- `docs/ui-kickoff/design/prototype/README.md` — how to read the prototype source

This repo already has `CLAUDE.md`, `AGENTS.md`, `openspec/`, `docs/`, `skills/`, `evals/`, `tests/`, `briefs/` and a `justfile`. Follow the existing conventions in all of them; where they conflict with the bundle, the repo wins and you note the difference.

Treat the prototype as a specification of intent, not implementation. **Design** items must match it. **Pattern** items keep the behaviour but adapt to real data (for example, floor lanes come from the real pipeline stages, not the prototype's four). **Simulated** items must be replaced by real data or removed. **Out of scope** items must not be built.

## Phase 1 — Gap analysis (then stop)

Explore the repo and write `docs/ui-kickoff/gap-analysis.md` containing:

1. **The CLI today**: crate layout, command structure (where top-level commands such as `fx ui` would live), async runtime if any, existing dependencies, how it is built and released.
2. **Domain mapping**: for every row in the feature inventory tagged Design or Pattern, where the data or behaviour lives in the code today (file and function), or "missing". Cover at least: issues and their source, the queue, agent/run lifecycle and its states, pipeline stages, concurrency limit, worktrees, diffs, OpenSpec change folders per run, terminal/process handling, merging, events or logs that could feed an event stream.
3. **API surface**: the smallest set of endpoints that covers the mapped features, following `design/architecture.md` unless the code shows a simpler way.
4. **Front-end build**: whether there is any existing web code; the proposed toolchain and how assets get embedded in the binary; how the front-end build fits the `justfile`.
5. **Conventions**: what `CLAUDE.md`, `AGENTS.md` and `openspec/` require (spec layout, naming, validation), and what the top-level `skills/` folder is for. If it holds skills the product ships, the design-language skill does not belong there.
6. **Risks and conflicts**: anything in the prototype that the code makes hard or contradicts.
7. **Open questions**: only the ones the code cannot answer, numbered, each with your recommended answer.

Do not write any other files. Stop and ask me the open questions.

## Phase 2 — Design language and skill (after my answers)

1. Create `docs/design/` from `docs/ui-kickoff/design/handoff.md`, split into short files only if it helps; keep the glossary and rules verbatim unless my answers changed them.
2. Put `docs/ui-kickoff/design/tokens.css` where the front end will load it.
3. Install the skill from `docs/ui-kickoff/skill/design-language/` into `.claude/skills/design-language/` (or wherever `CLAUDE.md` says project skills for Claude Code live — not the product's `skills/` folder), set paths in its `check.config.json` to match the repo, and run the check once to prove it works (it should pass on an empty front end).
4. Add a `just design-check` recipe that runs the check, and mention it in `CLAUDE.md` so every agent uses it.
5. Copy the prototype into `docs/design/prototype/` as a read-only reference.

## Phase 3 — OpenSpec plan (then stop)

1. Using `docs/ui-kickoff/design/openspec-plan.md`, the gap analysis and the existing specs in `openspec/`, write the final ordered list of changes with one-paragraph scopes, adapted to what the code needs.
2. Scaffold only the **first** change with the OpenSpec CLI, following the proposal conventions (design references, fidelity note, tasks ending with the design-language check), and validate it.
3. Stop for my approval.

## After that

Implement one change at a time. Before marking any change done: run `just design-check`, run the tests, and for UI changes compare against the prototype screens listed in the change's fidelity note.
