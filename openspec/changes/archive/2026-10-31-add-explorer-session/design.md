## Context

`acp::converse` keeps one ACP session open and asks `next(&Reply)` for each following prompt. `bot::run` is its only user and writes the attempt and cost itself, once the conversation ends, with a retry for a bad report. The lead already ends replies with a fenced json block. Triage's notes confirm `Phase::Parent`, `parent::Outline` and `parent::render` exist.

## Decisions

**A new `src/explore.rs`** holds the breakdown, the actions and the session. Keeping it out of `ui.rs` and `api.rs` keeps those to routing.

**The breakdown** is `outline` (`parent::Outline` minus `later`), `next: Vec<Draft>`, `later: Vec<LaterItem>`, and a draft counter. Ids: drafts `d1…` from the counter, never reused; Later lines `l1…` assigned in order when the session opens and for each new Later item, from their own counter. A Later line is a `parent::Later` (title, note); a draft also has a summary. Moving a draft to `later` drops its summary (a Later line has none) and moving back gives it an empty one. `position` is an index into the target list, clamped; absent means the end.

**Actions are parsed and applied one by one.** The reply's last fenced `json` block is parsed as `{"actions": [...]}`. If missing or not parsing, nothing is applied and the error goes in the next prompt. If it parses, each action is applied in order; one that names an unknown id or is otherwise refused is skipped with a reason and the rest still apply. Refusals attach to the message (`refused`) and prefix the next prompt. A `check(item, action)` function is the single place the item-state rules live, so #150 adds filed sub-issues there. Ids starting `#` are refused for now: "filed sub-issues cannot be changed yet".

**The session** runs `acp::converse` on a thread. `next` applies the reply's actions, marks the session not busy, then blocks on an `mpsc::Receiver<Input>` (`Message(String)` or `Close`) and returns the message with refusals, or `None` on close. The state is one `Mutex<State>` shared with the handlers (`Arc<Session>`): messages, breakdown, `busy`, `activity`, `usd`, `model`. The sender is in the `Session`. `POST …/messages` returns 409 when `busy`, otherwise records the message, sets `busy` and sends it. The first prompt is built by the role's prompt template, so the session starts busy.

**Activity.** `converse` takes one more parameter, `on_tool: Option<&dyn Fn(&str)>`, which `record` calls with a tool's title when a `ToolCall` or a titled `ToolCallUpdate` arrives. `bot::run` and `init` pass `None`. The session stores the title as `activity`, and reads `usd` from `reply.cost` after each turn. `model` is the model `first_model` settled on.

**Ledger.** The tail of `bot::run` (AttemptStarted, `end_attempt` with `Cost`) is pulled out of its `end` closure into a function in `bot.rs` that takes the issue, attempt, stage, role, tier, model, the `Ended` and the spent `Reply`, so the explorer writes the same records. It is called once when the session thread finishes: outcome `Done` when the person closes it, `Stuck` when the agent fails or stops, `Interrupted` on Ctrl-C. Attempt number from `next_attempt`, taken when the session ends. Transcript: `ctx.project.transcript(n, "<attempt>-explore")`, with the attempt number taken when the session starts so the file is stable.

**Cwd and model.** The session runs in the project checkout (`ctx.project` root), read-only through the role's flag. It uses `bot::first_model` for the tier, like `run`.

**Starting.** `explore::start(driver, n)`: if a session is open, return it. Else refuse on `log::live`; then view the issue; if not already a parent, set `Phase::Parent` and rewrite the body with `parent::render` with an empty Outcome and the old body under Original issue. A body that already parses as a parent is left alone. Sessions are keyed by issue in `Driver.explores: Mutex<HashMap<u64, Arc<Session>>>`; finished sessions are removed when the thread ends.

The prompt for a fresh parent gives the explorer the original body; the in-memory outline starts empty, since `parent::parse` rejects an empty Outcome. Nothing writes the outline back to the body in this change; #150 does when it files.

**State JSON** follows the issue's shape. `filed` comes from `gh.sub_issues(n)` with `parent::state`; `readOnly` is true for every filed sub-issue for now. `GET` 404s when no session is open.

## Risks

- A session thread outliving the server: `ui` already joins the driver's threads at shutdown; sessions get closed there too (Close sent, then joined).
- Agent crash mid-session: the thread ends, the ledger records Stuck and the next `GET` is 404; the person starts again.
