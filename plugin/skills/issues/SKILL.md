---
name: issues
description: "List this repository's open GitHub issues with their fx stage, the state of each issue's agent in herdr, and what needs the person. Use when the person asks what is open, where things stand or what needs them."
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *), Bash(hc read *)
---

# List issues

fx's fixed steps are in its script, run as `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" <action>`. Where `${CLAUDE_PLUGIN_ROOT}` is shown as written rather than filled in, it means this plugin's folder: two levels above this skill's folder. Its errors say what to do next; show them to the person.

```bash
bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" issues
```

It prints every open issue, newest first, with its kind and `fx:` stage, the state of its agent in herdr (blocked, working, done, idle, exited, or running when herdr reports no status), and the next step.

Show the person the table as it is, in a code block. Under it, list what needs them, most urgent first:

1. **Blocked agents.** Read the end of each one's screen with `hc read <terminal> --lines 40` and say in one line what it is waiting for. The line under the table names the terminals, such as `factory-47` for #47.
2. **Agents that are done or idle,** with what each says it did, read the same way.
3. **Everything else whose next step starts with `needs you`.**

Leave out what needs nothing from them. Don't start, stop or message any agent.
