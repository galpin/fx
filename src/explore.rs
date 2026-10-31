use crate::acp::{self, Reply};
use crate::bot::{self, Ended, Job};
use crate::gh::{Issue, Phase};
use crate::parent::{self, Outline};
use crate::report::{Outcome, Role, Stage};
use crate::ui::Driver;
use crate::{Ctx, log, out, roles, triage};
use anyhow::{Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fmt;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum List {
    Next,
    Later,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    AddIssue {
        list: List,
        title: String,
        #[serde(default)]
        summary: String,
        note: Option<String>,
        position: Option<usize>,
    },
    RemoveIssue {
        id: String,
    },
    MoveIssue {
        id: String,
        list: List,
        position: Option<usize>,
    },
    EditIssue {
        id: String,
        title: Option<String>,
        summary: Option<String>,
        note: Option<String>,
    },
    SetOutline {
        outcome: String,
        #[serde(default)]
        decided: Vec<String>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Actions {
    actions: Vec<Action>,
}

// A draft in Next, or a line in Later, which has no summary.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Item {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub note: Option<String>,
}

#[derive(Default, Debug)]
pub struct Breakdown {
    pub outcome: String,
    pub decided: Vec<String>,
    pub next: Vec<Item>,
    pub later: Vec<Item>,
    drafts: u32,
    lines: u32,
}

// What a reply's actions did: its text before them, each applied action as shown, and why each
// other was refused.
#[derive(Default, Debug)]
pub struct Applied {
    pub text: String,
    pub actions: Vec<Value>,
    pub refused: Vec<String>,
}

impl Breakdown {
    pub fn new(outline: &Outline) -> Self {
        let mut breakdown = Breakdown {
            outcome: outline.outcome.clone(),
            decided: outline.decided.clone(),
            ..Breakdown::default()
        };
        for line in &outline.later {
            let id = breakdown.id(List::Later);
            breakdown.later.push(Item {
                id,
                title: line.title.clone(),
                summary: None,
                note: line.note.clone(),
            });
        }
        breakdown
    }

    // Applies the actions in the reply's json block in order. Err when the block is missing or
    // does not parse, and then nothing is applied.
    pub fn apply(&mut self, reply: &str) -> Result<Applied, String> {
        let (text, block) = bot::json_block(reply)?;
        let Actions { actions } = serde_json::from_str(&block).map_err(|e| e.to_string())?;
        let mut applied = Applied {
            text,
            ..Applied::default()
        };
        for action in &actions {
            match self.act(action) {
                Ok(shown) => applied.actions.push(shown),
                Err(reason) => applied.refused.push(reason),
            }
        }
        Ok(applied)
    }

    fn act(&mut self, action: &Action) -> Result<Value, String> {
        let mut shown = serde_json::to_value(action).expect("an action serialises");
        match action {
            Action::AddIssue {
                list,
                title,
                summary,
                note,
                position,
            } => {
                let item = Item {
                    id: self.id(*list),
                    title: title.clone(),
                    summary: (*list == List::Next).then(|| summary.clone()),
                    note: note.clone(),
                };
                shown["id"] = json!(item.id);
                self.insert(*list, item, *position);
            }
            Action::RemoveIssue { id } => {
                self.take(id)?;
            }
            Action::MoveIssue { id, list, position } => {
                let (from, mut item) = self.take(id)?;
                if from != *list {
                    item.id = self.id(*list);
                    item.summary = (*list == List::Next).then(String::new);
                    shown["as"] = json!(item.id);
                }
                self.insert(*list, item, *position);
            }
            Action::EditIssue {
                id,
                title,
                summary,
                note,
            } => {
                check(id)?;
                let item = self
                    .next
                    .iter_mut()
                    .chain(&mut self.later)
                    .find(|i| i.id == *id)
                    .ok_or_else(|| missing(id))?;
                if let Some(title) = title {
                    item.title = title.clone();
                }
                if let (Some(old), Some(new)) = (&mut item.summary, summary) {
                    *old = new.clone();
                }
                if note.is_some() {
                    item.note = note.clone();
                }
            }
            Action::SetOutline { outcome, decided } => {
                self.outcome = outcome.clone();
                self.decided = decided.clone();
            }
        }
        Ok(shown)
    }

    // Drafts and Later lines number apart, and a number is never given out twice.
    fn id(&mut self, list: List) -> String {
        match list {
            List::Next => {
                self.drafts += 1;
                format!("d{}", self.drafts)
            }
            List::Later => {
                self.lines += 1;
                format!("l{}", self.lines)
            }
        }
    }

    fn list(&mut self, list: List) -> &mut Vec<Item> {
        match list {
            List::Next => &mut self.next,
            List::Later => &mut self.later,
        }
    }

    fn insert(&mut self, list: List, item: Item, position: Option<usize>) {
        let items = self.list(list);
        let at = position.map_or(items.len(), |p| p.min(items.len()));
        items.insert(at, item);
    }

    fn take(&mut self, id: &str) -> Result<(List, Item), String> {
        check(id)?;
        for list in [List::Next, List::Later] {
            let items = self.list(list);
            if let Some(at) = items.iter().position(|i| i.id == id) {
                return Ok((list, items.remove(at)));
            }
        }
        Err(missing(id))
    }
}

// What an item's state allows. Drafts and Later lines allow everything.
fn check(id: &str) -> Result<(), String> {
    if id.starts_with('#') {
        return Err(format!(
            "{id} is filed, and filed sub-issues cannot be changed yet"
        ));
    }
    Ok(())
}

fn missing(id: &str) -> String {
    format!("there is no {id}")
}

enum Input {
    Message(String),
    Close,
}

// Sending while the explorer is still replying.
#[derive(Debug)]
pub struct Busy;

impl fmt::Display for Busy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("the explorer is still replying; send again once it has")
    }
}

impl std::error::Error for Busy {}

#[derive(Default)]
struct State {
    busy: bool,
    closing: bool,
    activity: Option<String>,
    model: String,
    usd: f64,
    messages: Vec<Value>,
    breakdown: Breakdown,
    filed: Vec<(Issue, &'static str)>,
}

// One explorer conversation on a parent, run on a thread of its own. The handlers read its state
// and send it the person's messages.
pub struct Session {
    state: Mutex<State>,
    input: Sender<Input>,
}

impl Session {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn send(&self, text: &str) -> Result<()> {
        let mut state = self.lock();
        if state.busy {
            return Err(Busy.into());
        }
        self.input
            .send(Input::Message(text.to_string()))
            .map_err(|_| anyhow!("the explorer has stopped; open Explore again"))?;
        state.messages.push(json!({ "from": "you", "text": text }));
        state.busy = true;
        Ok(())
    }

    // The session stays open until its thread ends, so a turn still running finishes first.
    pub fn close(&self) {
        self.lock().closing = true;
        let _ = self.input.send(Input::Close);
    }

    pub fn state(&self) -> Value {
        let state = self.lock();
        let filed: Vec<Value> = state
            .filed
            .iter()
            .map(|(sub, sub_state)| {
                json!({
                    "id": format!("#{}", sub.number),
                    "number": sub.number,
                    "title": sub.title,
                    "state": sub_state,
                    "readOnly": true,
                })
            })
            .collect();
        let breakdown = &state.breakdown;
        json!({
            "busy": state.busy,
            "activity": state.activity,
            "model": state.model,
            "usd": state.usd,
            "messages": state.messages,
            "outline": { "outcome": breakdown.outcome, "decided": breakdown.decided },
            "next": breakdown.next,
            "later": breakdown.later,
            "filed": filed,
        })
    }

    // Applies the reply's actions, then waits for the person: their message, led by anything the
    // explorer should know about its last actions, or None once the session is closed.
    fn answered(
        &self,
        ctx: &Ctx,
        number: u64,
        reply: &Reply,
        input: &Receiver<Input>,
    ) -> Option<String> {
        let filed = filed(ctx, number);
        let refused = {
            let mut state = self.lock();
            let applied = state
                .breakdown
                .apply(&reply.text)
                .unwrap_or_else(|error| Applied {
                    text: reply.text.clone(),
                    refused: vec![format!("no action was applied: {error}")],
                    ..Applied::default()
                });
            state.messages.push(json!({
                "from": "explorer",
                "text": applied.text,
                "actions": applied.actions,
                "refused": applied.refused,
            }));
            if let Ok(filed) = filed {
                state.filed = filed;
            }
            state.usd = reply.cost;
            state.busy = false;
            state.activity = None;
            applied.refused
        };
        let Ok(Input::Message(text)) = input.recv() else {
            return None;
        };
        if refused.is_empty() {
            return Some(text);
        }
        let reasons: String = refused.iter().map(|r| format!("- {r}\n")).collect();
        Some(format!(
            "factory did not apply all of your last reply's actions:\n{reasons}End each reply with one fenced json block of actions.\n\nThe person's message:\n\n{text}"
        ))
    }
}

fn explores(driver: &Driver) -> MutexGuard<'_, HashMap<u64, Arc<Session>>> {
    driver.explores.lock().unwrap_or_else(|e| e.into_inner())
}

// The session on #`number`, unless there is none or it is closing.
pub fn open(driver: &Driver, number: u64) -> Option<Arc<Session>> {
    explores(driver)
        .get(&number)
        .filter(|s| !s.lock().closing)
        .cloned()
}

// Ends the session on #`number`, discarding its drafts. False when none is open.
pub fn close(driver: &Driver, number: u64) -> bool {
    let Some(session) = open(driver, number) else {
        return false;
    };
    session.close();
    true
}

// The session on #`number`, or an error while one is closing.
fn existing(driver: &Driver, number: u64) -> Result<Option<Arc<Session>>> {
    let Some(session) = explores(driver).get(&number).cloned() else {
        return Ok(None);
    };
    if session.lock().closing {
        bail!("the last Explore on #{number} is still closing; try again shortly");
    }
    Ok(Some(session))
}

// The open session on #`number`, or a new one. Starting makes the issue a parent, in the explore
// format; an issue with a change is refused.
pub fn start(driver: &Arc<Driver>, number: u64) -> Result<Arc<Session>> {
    let ctx = &driver.ctx;
    if let Some(session) = existing(driver, number)? {
        return Ok(session);
    }
    if log::live(&ctx.log.events(number)?) {
        bail!("#{number} has a change; drop it with `fx drop {number}` first");
    }
    let mut issue = ctx.gh.view(number)?;
    if issue.phase() != Some(Phase::Parent) {
        ctx.gh.label(number, Some(Phase::Parent), false, &[], &[])?;
    }
    let outline = match parent::parse(&issue.body) {
        Ok(outline) => outline,
        Err(_) => {
            let outline = Outline {
                outcome: String::new(),
                decided: Vec::new(),
                later: Vec::new(),
            };
            let body = parent::render(&outline, &issue.body);
            if body != issue.body {
                ctx.gh.edit_body(number, &body)?;
                issue.body = body;
            }
            outline
        }
    };
    let breakdown = Breakdown::new(&outline);
    let filed = filed(ctx, number)?;
    let first = prompt(ctx, &issue, &breakdown, &filed)?;
    let (input, received) = mpsc::channel();
    let session = Arc::new(Session {
        state: Mutex::new(State {
            busy: true,
            breakdown,
            filed,
            ..State::default()
        }),
        input,
    });
    // The GitHub calls above run unlocked; were two requests racing, the first to get here wins.
    {
        let mut explores = explores(driver);
        if let Some(session) = explores.get(&number) {
            return Ok(session.clone());
        }
        explores.insert(number, session.clone());
    }
    let (owner, ours) = (driver.clone(), session.clone());
    let thread = std::thread::spawn(move || {
        let ctx = &owner.ctx;
        let job = Job {
            issue: number,
            role: Role::Explorer,
            stage: Stage::Explore,
            tier: bot::tier(ctx, Role::Explorer),
            cwd: &ctx.project.root,
            prompt: first,
        };
        if let Err(e) = out::with_issue(number, || run(ctx, &job, &ours, &received)) {
            out::failed(&format!("#{number}: {e:#}"));
        }
        explores(&owner).remove(&number);
    });
    driver.explored(thread);
    Ok(session)
}

// Converses until the person closes the session or the agent stops, then writes the session to
// the ledger as one attempt.
fn run(ctx: &Ctx, job: &Job, session: &Session, input: &Receiver<Input>) -> Result<()> {
    let attempt = bot::next_attempt(ctx, job.issue)?;
    let transcript = ctx
        .project
        .transcript(job.issue, &format!("{attempt}-explore"))?;
    let started = Instant::now();
    let doing = |title: &str| session.lock().activity = Some(title.to_string());
    let (model, reply) = bot::first_model(ctx, job.tier, |agent, name, model| {
        session.lock().model = model.to_string();
        acp::converse(
            agent,
            name,
            job.cwd,
            &transcript,
            job.prompt.clone(),
            roles::get(job.role).read_only,
            Some(&doing),
            |reply| session.answered(ctx, job.issue, reply, input),
        )
    })?;
    let (ended, spent) = match reply {
        Err(e) => (
            Ended::plain(Outcome::Stuck, format!("the agent failed: {e:#}")),
            Reply::default(),
        ),
        Ok(reply) if out::interrupted() => {
            (Ended::plain(Outcome::Interrupted, "interrupted"), reply)
        }
        Ok(reply) => match &reply.stopped {
            Some(reason) => (
                Ended::plain(Outcome::Stuck, format!("the agent stopped: {reason}")),
                reply,
            ),
            None => (Ended::plain(Outcome::Done, "closed"), reply),
        },
    };
    bot::end_attempt(ctx, job, attempt, model, started, ended, &spent)
}

// The issue's sub-issues on GitHub, each with its state; one closed without merging is left out.
fn filed(ctx: &Ctx, number: u64) -> Result<Vec<(Issue, &'static str)>> {
    let mut filed = Vec::new();
    for sub in ctx.gh.sub_issues(number)? {
        if let Some(state) = parent::state(&sub, &ctx.log.events(sub.number)?) {
            filed.push((sub, state));
        }
    }
    Ok(filed)
}

fn prompt(
    ctx: &Ctx,
    issue: &Issue,
    breakdown: &Breakdown,
    filed: &[(Issue, &str)],
) -> Result<String> {
    let filed: String = filed
        .iter()
        .map(|(sub, state)| format!("- #{}: {} ({state})\n", sub.number, sub.title))
        .collect();
    Ok(bot::render(
        &roles::get(Role::Explorer).prompt,
        &[
            ("repo", &ctx.project.repo),
            ("number", &issue.number.to_string()),
            ("skills", &bot::skill_list(ctx, Role::Explorer)?),
            ("issue", &triage::issue_text(issue)),
            ("filed", &none_if_empty(filed)),
            ("next", &items(&breakdown.next)),
            ("later", &items(&breakdown.later)),
        ],
    ))
}

fn items(items: &[Item]) -> String {
    let lines: String = items
        .iter()
        .map(|item| {
            let mut line = format!("- {}: {}", item.id, item.title);
            if let Some(summary) = item.summary.as_deref().filter(|s| !s.is_empty()) {
                line.push_str(&format!(". {summary}"));
            }
            if let Some(note) = &item.note {
                line.push_str(&format!(" ({note})"));
            }
            line + "\n"
        })
        .collect();
    none_if_empty(lines)
}

fn none_if_empty(lines: String) -> String {
    if lines.is_empty() {
        "(none)\n".into()
    } else {
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parent::Later;

    fn reply(actions: Value) -> String {
        format!("Here.\n```json\n{}\n```\n", json!({ "actions": actions }))
    }

    fn add(list: &str, title: &str) -> Value {
        json!({ "tool": "add_issue", "list": list, "title": title, "summary": "s" })
    }

    fn ids(items: &[Item]) -> Vec<&str> {
        items.iter().map(|i| i.id.as_str()).collect()
    }

    #[test]
    fn actions_apply_in_order() {
        let mut breakdown = Breakdown::default();
        let applied = breakdown
            .apply(&reply(json!([
                add("next", "One"),
                { "tool": "move_issue", "id": "d1", "list": "later", "position": 0 },
            ])))
            .unwrap();
        assert!(breakdown.next.is_empty());
        assert_eq!(ids(&breakdown.later), ["l1"]);
        assert_eq!(breakdown.later[0].title, "One");
        assert_eq!(breakdown.later[0].summary, None);
        assert_eq!(applied.actions[0]["id"], "d1");
        assert_eq!(applied.actions[1]["as"], "l1");
    }

    #[test]
    fn a_draft_id_is_never_reused() {
        let mut breakdown = Breakdown::default();
        breakdown
            .apply(&reply(json!([
                add("next", "One"),
                { "tool": "remove_issue", "id": "d1" },
                add("next", "Two"),
            ])))
            .unwrap();
        assert_eq!(ids(&breakdown.next), ["d2"]);
    }

    #[test]
    fn later_lines_from_the_body_are_numbered_first() {
        let mut breakdown = Breakdown::new(&Outline {
            outcome: String::new(),
            decided: Vec::new(),
            later: vec![Later {
                title: "Old".into(),
                note: None,
            }],
        });
        breakdown
            .apply(&reply(json!([add("later", "New")])))
            .unwrap();
        assert_eq!(ids(&breakdown.later), ["l1", "l2"]);
    }

    #[test]
    fn a_position_places_the_item_and_one_past_the_end_appends() {
        let mut breakdown = Breakdown::default();
        breakdown
            .apply(&reply(json!([
                add("next", "A"),
                add("next", "B"),
                { "tool": "add_issue", "list": "next", "title": "C", "position": 0 },
                { "tool": "move_issue", "id": "d1", "list": "next", "position": 9 },
            ])))
            .unwrap();
        assert_eq!(ids(&breakdown.next), ["d3", "d2", "d1"]);
        assert_eq!(breakdown.next[0].summary.as_deref(), Some(""));
    }

    #[test]
    fn a_later_line_moved_to_next_becomes_a_draft() {
        let mut breakdown = Breakdown::default();
        breakdown
            .apply(&reply(json!([
                add("later", "A"),
                { "tool": "move_issue", "id": "l1", "list": "next" },
                { "tool": "edit_issue", "id": "d1", "summary": "now", "note": "first" },
            ])))
            .unwrap();
        assert!(breakdown.later.is_empty());
        let draft = &breakdown.next[0];
        assert_eq!(
            (
                draft.id.as_str(),
                draft.summary.as_deref(),
                draft.note.as_deref()
            ),
            ("d1", Some("now"), Some("first"))
        );
    }

    #[test]
    fn an_unknown_or_filed_item_is_refused_and_the_rest_apply() {
        let mut breakdown = Breakdown::default();
        let applied = breakdown
            .apply(&reply(json!([
                { "tool": "remove_issue", "id": "d9" },
                { "tool": "edit_issue", "id": "#147", "title": "x" },
                add("next", "One"),
                { "tool": "set_outline", "outcome": "Done", "decided": ["a"] },
            ])))
            .unwrap();
        assert_eq!(
            applied.refused,
            [
                "there is no d9",
                "#147 is filed, and filed sub-issues cannot be changed yet"
            ]
        );
        assert_eq!(ids(&breakdown.next), ["d1"]);
        assert_eq!(
            (breakdown.outcome.as_str(), breakdown.decided.len()),
            ("Done", 1)
        );
    }

    #[test]
    fn a_missing_or_malformed_block_applies_nothing() {
        let mut breakdown = Breakdown::default();
        assert_eq!(
            breakdown.apply("No block.").unwrap_err(),
            "no fenced json block"
        );
        let unknown = reply(json!([add("next", "One"), { "tool": "file_issue" }]));
        assert!(breakdown.apply(&unknown).is_err());
        assert!(breakdown.apply("```json\n{\"actions\": [\n```").is_err());
        assert!(breakdown.next.is_empty());
    }
}
