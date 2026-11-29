---
name: triage
description: "Triage GitHub issues the way fx does: decide whether each is clear enough to build, and rewrite it into fx's issue format. Use when the person asks to triage an issue."
argument-hint: "<issue> [issue...]"
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *), Bash(gh issue view *), Bash(gh issue edit *), Bash(gh issue comment *)
---

# Triage

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person. Answer the person in Markdown, with a Markdown table for anything that is a table.

Triage each issue the person named. Read `references/triage-issue.md` and `references/review-required.md` in this skill's folder first and follow them; this file only says how to read the issue and where the verdict goes.

## 1. Read

```bash
gh issue view <issue> --json number,title,body,comments,labels,state,url
```

Read every comment, including fx's own earlier verdicts and the answers people gave to them. You may read and search the repository. Don't change files, run the project or commit.

If the issue is labelled `fx: needs info` and no comment follows fx's latest verdict, its questions have no answers yet: ask them first, as in 5, then read the issue again. Any comment after the verdict counts as an answer for you to weigh.

## 2. Decide

Work out the verdict as `triage-issue` describes: the state (`ready`, `needs info`, `explore` or `not planned`), the kind, a one-sentence summary, any questions, the body in the issue format, a new title only if the current one is unclear, notes for whoever builds it, and for `ready` or `needs info` the `spec` and `human` decisions with a reason each.

## 3. Write it to the issue

Write each step in order. For text with more than one line, write it to a temporary file and pass `--body-file`, so nothing in it is read by the shell.

**Body**, for `ready` or `needs info` only. Your rewritten body, starting with its marker line such as `<!-- fx:issue v1 bug -->`, followed by the reporter's original:

- If the current body has a `<details><summary>Original issue</summary>` section, keep that section exactly as it is. If you are also changing the title and the section doesn't start with a `**Title:**` line, add `**Title:** <the current title>` and a blank line as its first line.
- Otherwise, if the current body is empty or already starts with `<!-- fx:issue v1 `, use your body alone.
- Otherwise, add the current body, trimmed, as a new section, with the title line only when you change the title:

  ```markdown
  <details><summary>Original issue</summary>

  **Title:** <the current title>

  <the current body>

  </details>
  ```

```bash
gh issue edit <issue> --body-file <file>
```

**Title**, only if you give a new one:

```bash
gh issue edit <issue> --title "<new title>"
```

**Labels.** The stage is `ready`, `needs info` or `parent` (for explore), or `none` for not planned. The kind label is `bug`, `enhancement` (feature), `performance`, `documentation` (docs), `chore` or `question`.

```bash
bash fx.sh label <issue> <stage> <kind label>
```

For not planned, also add `duplicate` when it duplicates another issue, else `wontfix`:

```bash
gh issue edit <issue> --add-label wontfix
```

**Comment.** fx and its commands read these lines back, so keep the format exactly:

```markdown
**This issue <headline>.** Kind: <kind label>

<summary>

**Questions**
1. <question>
   - <option>
   - <option> (recommended)

Duplicate of #<n>.

spec: <yes|no|n/a> (<reason>)
human: <none|merge|full> (<reason>)

<details><summary>Notes for the builder</summary>

<notes>

</details>

<sub>factory</sub> <!-- fx -->
```

The headline is `is ready to propose`, `needs information`, `is too big for one change` or `is not planned`. Leave out the Questions section when there are none, the Duplicate line unless it is one, and the `spec` and `human` lines and the notes for explore and not planned. `go` gives the agent the issue's comments, so the notes reach whoever builds it. For explore, the comment is only:

```markdown
**This issue is too big for one change.** <reason> Break it down into sub-issues before building it.

<sub>factory</sub> <!-- fx -->
```

```bash
gh issue comment <issue> --body-file <file>
```

## 4. Report

Tell the person, for each issue, the verdict and summary in one line, with the issue's link. For `ready`, say they can start it with fx's `go`. For `needs info`, ask its questions, as in 5.

With several issues, finish each, asking its questions and triaging it again, before the next.

## 5. Ask the questions

Ask the person the verdict's questions with your agent's tool for asking a question if it has one, such as `AskUserQuestion` in Claude Code or `request_user_input` in Codex. Otherwise ask in plain text, numbered, with each question's options.

Give each question its options with the recommended one first, and let the person answer in their own words. `AskUserQuestion` takes up to four questions a call, each with two to four options and a header of up to 12 characters, and adds its own choice for a free answer; ask more than four questions over several calls, and give a question with fewer than two options as plain text.

If the person declines to answer now, stop: the issue stays `needs info`. Otherwise post their answers as one comment, then triage the issue again from 1:

```markdown
**Answers**
1. <question> <answer>
```

```bash
gh issue comment <issue> --body-file <file>
```
