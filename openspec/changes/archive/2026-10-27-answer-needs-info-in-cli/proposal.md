## Why

When triage ends in needs info, the person has to read the verdict comment on GitHub and reply there before they can carry on (#112). In a terminal, fx can ask the questions itself.

## What Changes

- After `fx triage <n>` gives a needs info verdict, in a terminal and with one issue number, fx asks each question in turn. A question with options shows them numbered, marks the recommended one, and takes a number. A question without options takes one line of text.
- Every prompt also offers **later**, which stops asking, posts nothing, and leaves the issue needs info.
- When every question is answered, fx posts the answers as one unsigned comment naming each question with its answer, then triages the issue again so the answers count as part of the report. The new verdict is shown like any other, and a needs info verdict asks again.
- Without a terminal, with several issue numbers, or with `--all`, nothing is asked and `fx triage` behaves as before.
- The `triage` and `cli` specs describe the prompts.

## Impact

- Code: `src/out.rs` (a numbered pick with later), `src/main.rs` (`triage_one`).
- Out of scope: the web UI (#111), `fx go`, changing what the triager asks.
