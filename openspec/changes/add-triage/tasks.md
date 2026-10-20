## 1. Bots

- [ ] 1.1 Port the ACP client: session, model choice, permissions, transcript, cost, cancel
- [ ] 1.2 Reports: parse the last fenced JSON block, check it, send it back once
- [ ] 1.3 Tiers and roles: the first available model of the role's tier
- [ ] 1.4 Bundled skills: copy the role skills into `skills/`, embed, write out on first use
- [ ] 1.5 Briefs: one draft per role in `briefs/`, rendered with placeholders
- [ ] 1.6 Attempts: `AttemptStarted` and `AttemptEnded` events, and the ledger line

## 2. Triage

- [ ] 2.1 factory's `triage-issue` skill, with the issue format
- [ ] 2.2 `fx triage`: run the triager, rewrite the body, set labels, comment, record the verdict
- [ ] 2.3 Offer to shape a ready issue

## 3. Tests

- [ ] 3.1 Report parsing, body rewriting, and `fx triage` end to end with the scripted agent and fake `gh`
