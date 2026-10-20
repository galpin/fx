## 1. Bots

- [x] 1.1 Port the ACP client: session, model choice, permissions, transcript, cost, cancel
- [x] 1.2 Reports: parse the last fenced JSON block, check it, send it back once
- [x] 1.3 Tiers and roles: the first available model of the role's tier
- [x] 1.4 Bundled skills: copy the role skills into `skills/`, embed, write out on first use
- [x] 1.5 Briefs: one draft per role in `briefs/`, rendered with placeholders
- [x] 1.6 Attempts: `AttemptStarted` and `AttemptEnded` events, and the ledger line

## 2. Triage

- [x] 2.1 factory's `triage-issue` skill, with the issue format
- [x] 2.2 `fx triage`: run the triager, rewrite the body, set labels, comment, record the verdict
- [x] 2.3 Offer to shape a ready issue (moved to add-change, which brings `fx shape`)

## 3. Tests

- [x] 3.1 Report parsing, body rewriting, and `fx triage` end to end with the scripted agent and fake `gh`
