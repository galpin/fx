---
description: List open issues with their fx stage, each agent's state in herdr, and what needs you
allowed-tools: Bash(bash .claude/fx/fx.sh issues), Bash(hc read:*)
---

Run, from the repository root:

```bash
bash .claude/fx/fx.sh issues
```

It prints every open issue, newest first, with its kind and `fx:` stage, the state of its agent in herdr (blocked, working, done, idle, exited, or running when hc reports no status), and the next step.

Show the person the table as it is, in a code block. Then, under it, list what needs them, most urgent first:

1. **Blocked agents.** Read the end of each one's screen and say in one line what it is waiting for:

   ```bash
   hc read <terminal> --lines 40
   ```

   The terminal is named in the line under the table, such as `factory-47` for #47.
2. **Agents that are done or idle**, with what each says it did, read the same way.
3. **Everything else whose next step starts with `needs you`.**

Leave out what needs nothing from them. Don't start, stop or message any agent.
