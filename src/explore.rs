use crate::acp::{self, Reply};
use crate::bot::{self, Ended, Job};
use crate::gh::{Issue, Phase};
use crate::parent::{self, Later, Outline};
use crate::report::{Outcome, Role, Stage};
use crate::ui::Driver;
use crate::{Ctx, drive, log, out, roles, triage};
use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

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
    SetTitle {
        title: String,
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
    // The parent's title, proposed by the explorer until the parent exists.
    pub title: String,
    pub parent: Option<u64>,
    pub outcome: String,
    pub decided: Vec<String>,
    pub next: Vec<Item>,
    pub later: Vec<Item>,
    // Changes to waiting filed sub-issues, held until they are filed.
    pub edits: BTreeMap<u64, Edit>,
    pub removals: BTreeSet<u64>,
    drafts: u32,
    lines: u32,
}

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Edit {
    pub title: Option<String>,
    pub body: Option<String>,
}

type Filed = [(Issue, &'static str)];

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
    pub fn apply(&mut self, reply: &str, filed: &Filed) -> Result<Applied, String> {
        let (text, block) = bot::json_block(reply)?;
        let Actions { actions } = serde_json::from_str(&block).map_err(|e| e.to_string())?;
        let mut applied = Applied {
            text,
            ..Applied::default()
        };
        for action in &actions {
            match self.act(action, filed) {
                Ok(shown) => applied.actions.push(shown),
                Err(reason) => applied.refused.push(reason),
            }
        }
        Ok(applied)
    }

    fn act(&mut self, action: &Action, filed: &Filed) -> Result<Value, String> {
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
            Action::RemoveIssue { id } => match waiting(id, filed)? {
                Some(number) => {
                    self.edits.remove(&number);
                    self.removals.insert(number);
                }
                None => {
                    self.take(id)?;
                }
            },
            Action::MoveIssue { id, list, position } => {
                if id.starts_with('#') {
                    return Err(format!(
                        "{id} is filed, and filed sub-issues are not in Next or Later"
                    ));
                }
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
                if let Some(number) = waiting(id, filed)? {
                    if self.removals.contains(&number) {
                        return Err(format!("{id} is being removed"));
                    }
                    if note.is_some() {
                        return Err(format!("{id} is filed and has no note"));
                    }
                    let edit = self.edits.entry(number).or_default();
                    edit.title = title.clone().or(edit.title.take());
                    edit.body = summary.clone().or(edit.body.take());
                    return Ok(shown);
                }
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
            Action::SetTitle { title } => {
                if let Some(number) = self.parent {
                    return Err(format!(
                        "#{number} exists, so its title is on GitHub and only the person changes it"
                    ));
                }
                let title = title.trim();
                if title.is_empty() {
                    return Err("the title is blank".into());
                }
                if title.chars().count() > 256 {
                    return Err("the title is over 256 characters, GitHub's limit".into());
                }
                self.title = title.to_string();
            }
        }
        Ok(shown)
    }

    fn outline(&self) -> Outline {
        Outline {
            outcome: self.outcome.clone(),
            decided: self.decided.clone(),
            later: self
                .later
                .iter()
                .map(|i| Later {
                    title: i.title.clone(),
                    note: i.note.clone(),
                })
                .collect(),
        }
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
        for list in [List::Next, List::Later] {
            let items = self.list(list);
            if let Some(at) = items.iter().position(|i| i.id == id) {
                return Ok((list, items.remove(at)));
            }
        }
        Err(missing(id))
    }
}

// The number of the filed sub-issue `id` names, if it names one that may change; None for a
// draft or a Later line, which always may.
fn waiting(id: &str, filed: &Filed) -> Result<Option<u64>, String> {
    let Some(number) = id.strip_prefix('#') else {
        return Ok(None);
    };
    let found = filed
        .iter()
        .find(|(sub, _)| sub.number.to_string() == number);
    match found {
        None => Err(missing(id)),
        Some((sub, "waiting")) => Ok(Some(sub.number)),
        Some((_, state)) => Err(format!("{id} is {state}")),
    }
}

fn missing(id: &str) -> String {
    format!("there is no {id}")
}

// What a session is kept under: its parent's number, or a draft key until the parent exists. A
// session that gets a parent is kept under both until it ends.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Key {
    Issue(u64),
    Draft(u32),
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Key::Issue(n) => write!(f, "#{n}"),
            Key::Draft(n) => write!(f, "d{n}"),
        }
    }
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
    notes: Vec<String>,
    draft: Option<u32>,
    transcript: Option<PathBuf>,
    unlabelled: bool,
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
        let breakdown = &state.breakdown;
        let filed: Vec<Value> = state
            .filed
            .iter()
            .map(|(sub, sub_state)| {
                let edit = breakdown.edits.get(&sub.number);
                json!({
                    "id": format!("#{}", sub.number),
                    "number": sub.number,
                    "title": edit.and_then(|e| e.title.as_ref()).unwrap_or(&sub.title),
                    "state": sub_state,
                    "readOnly": *sub_state != "waiting",
                    "edited": edit.is_some(),
                    "removed": breakdown.removals.contains(&sub.number),
                })
            })
            .collect();
        json!({
            "key": state.draft.map(|d| Key::Draft(d).to_string()),
            "number": breakdown.parent,
            "title": breakdown.title,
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

    fn summary(&self) -> Option<(Key, Value)> {
        let state = self.lock();
        if state.closing {
            return None;
        }
        let breakdown = &state.breakdown;
        let key = match (breakdown.parent, state.draft) {
            (Some(number), _) => Key::Issue(number),
            (None, Some(draft)) => Key::Draft(draft),
            (None, None) => return None,
        };
        let summary = json!({
            "key": key.to_string(),
            "number": breakdown.parent,
            "title": breakdown.title,
            "busy": state.busy,
            "drafts": breakdown.next.len(),
            "usd": state.usd,
        });
        Some((key, summary))
    }

    // Applies the reply's actions, then waits for the person: their message, led by anything the
    // explorer should know about its last actions, or None once the session is closed.
    fn answered(&self, ctx: &Ctx, reply: &Reply, input: &Receiver<Input>) -> Option<String> {
        let parent = self.lock().breakdown.parent;
        let filed = parent.map(|number| filed(ctx, number));
        let refused = {
            let mut state = self.lock();
            let State {
                breakdown,
                filed: known,
                ..
            } = &mut *state;
            let applied = breakdown
                .apply(&reply.text, known)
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
            if let Some(Ok(filed)) = filed {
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
        let mut told = std::mem::take(&mut self.lock().notes);
        if !refused.is_empty() {
            let reasons: String = refused.iter().map(|r| format!("- {r}\n")).collect();
            told.push(format!(
                "factory did not apply all of your last reply's actions:\n{reasons}End each reply with one fenced json block of actions."
            ));
        }
        if told.is_empty() {
            return Some(text);
        }
        Some(format!(
            "{}\n\nThe person's message:\n\n{text}",
            told.join("\n\n")
        ))
    }

    // Files the breakdown on a thread of its own and returns at once; the state says "Filing"
    // until it ends.
    pub fn file(self: &Arc<Self>, driver: &Arc<Driver>) -> Result<()> {
        {
            let mut state = self.lock();
            if state.busy {
                return Err(Busy.into());
            }
            state.busy = true;
            state.activity = Some("Filing".into());
        }
        let (owner, session) = (driver.clone(), self.clone());
        let thread = std::thread::spawn(move || {
            let ctx = &owner.ctx;
            let mut lines = Vec::new();
            if let Err(e) = session.file_steps(&owner, &mut lines) {
                lines.push(format!("Filing stopped: {e:#}"));
            }
            let parent = session.lock().breakdown.parent;
            let filed = parent.map(|number| filed(ctx, number));
            let mut state = session.lock();
            if let Some(Ok(filed)) = filed {
                state.filed = filed;
            }
            let text = lines.join("\n");
            state
                .messages
                .push(json!({ "from": "factory", "text": text }));
            state
                .notes
                .push(format!("factory filed the breakdown:\n{text}"));
            state.busy = false;
            state.activity = None;
        });
        driver.explored(thread);
        Ok(())
    }

    // Each line says what was done; the first error stops the rest, but every
    // issue created or edited before it is still triaged.
    fn file_steps(self: &Arc<Self>, driver: &Driver, lines: &mut Vec<String>) -> Result<()> {
        let ctx = &driver.ctx;
        let number = self.parent(driver, lines)?;
        out::with_issue(number, || {
            let mut triage_these = Vec::new();
            let filing = self.file_changes(ctx, number, lines, &mut triage_these);
            for sub in triage_these {
                out::with_issue(sub, || triage::triage(ctx, sub))?;
                lines.push(format!("#{sub} is triaged."));
            }
            filing
        })
    }

    // The parent's number, creating the parent first for an exploration that has none. The number
    // is kept as soon as the issue exists, so a failed step after it never makes a second parent,
    // and the label is tried again on each filing until it is on.
    fn parent(self: &Arc<Self>, driver: &Driver, lines: &mut Vec<String>) -> Result<u64> {
        let ctx = &driver.ctx;
        let (parent, title, outline, transcript) = {
            let state = self.lock();
            let b = &state.breakdown;
            match b.parent {
                Some(number) if !state.unlabelled => return Ok(number),
                parent => (
                    parent,
                    b.title.clone(),
                    b.outline(),
                    state.transcript.clone(),
                ),
            }
        };
        let number = match parent {
            Some(number) => number,
            None => {
                if title.is_empty() {
                    bail!(
                        "the parent has no title yet; ask the explorer to propose one with set_title"
                    );
                }
                let number = ctx.gh.create_issue(&title, &parent::render(&outline, ""))?;
                {
                    let mut state = self.lock();
                    state.breakdown.parent = Some(number);
                    state.unlabelled = true;
                }
                explores(driver).insert(Key::Issue(number), self.clone());
                lines.push(format!("#{number} is created as the parent."));
                if let Some(from) = transcript {
                    let attempt = bot::next_attempt(ctx, number)?;
                    let to = ctx
                        .project
                        .transcript(number, &format!("{attempt}-explore"))?;
                    std::fs::rename(&from, &to)?;
                    self.lock().transcript = Some(to);
                }
                number
            }
        };
        ctx.gh
            .label(number, Some(Phase::Parent), false, &[], &[])
            .with_context(|| {
                format!(
                    "#{number} is not labelled `fx: parent` yet; File and triage again to label it"
                )
            })?;
        self.lock().unlabelled = false;
        Ok(number)
    }

    fn file_changes(
        &self,
        ctx: &Ctx,
        number: u64,
        lines: &mut Vec<String>,
        triage_these: &mut Vec<u64>,
    ) -> Result<()> {
        let (drafts, outline, edits, removals) = {
            let state = self.lock();
            let b = &state.breakdown;
            (
                b.next.clone(),
                b.outline(),
                b.edits.clone(),
                b.removals.clone(),
            )
        };
        for draft in &drafts {
            let new = ctx
                .gh
                .create_issue(&draft.title, draft.summary.as_deref().unwrap_or_default())?;
            ctx.gh.add_sub_issue(number, new).with_context(|| {
                format!(
                    "#{new} was created for {} but not attached to #{number}",
                    draft.id
                )
            })?;
            self.lock().breakdown.next.retain(|i| i.id != draft.id);
            lines.push(format!("{} is now #{new}.", draft.id));
            triage_these.push(new);
        }
        let parent = ctx.gh.view(number)?;
        let body = parent::render(&outline, &parent.body);
        if body != parent.body {
            ctx.gh.edit_body(number, &body)?;
        }
        lines.push("The outline and the Later lines are written to the parent.".into());
        for (sub, change) in edits
            .iter()
            .map(|(n, e)| (*n, Some(e)))
            .chain(removals.iter().map(|n| (*n, None)))
        {
            let sub_issue = ctx.gh.view(sub)?;
            let now = parent::state(&sub_issue, &ctx.log.events(sub)?);
            if now != Some("waiting") {
                let now = now.unwrap_or("closed");
                lines.push(format!(
                    "#{sub} is {now} now, so its change was not applied."
                ));
            } else if let Some(edit) = change {
                if let Some(title) = &edit.title {
                    ctx.gh.edit_title(sub, title)?;
                }
                if let Some(body) = &edit.body {
                    ctx.gh.edit_body(sub, body)?;
                }
                lines.push(format!("#{sub} is edited."));
                triage_these.push(sub);
            } else {
                drive::close(ctx, sub)?;
                lines.push(format!("#{sub} is closed as not planned."));
            }
            let mut state = self.lock();
            state.breakdown.edits.remove(&sub);
            state.breakdown.removals.remove(&sub);
        }
        Ok(())
    }
}

fn explores(driver: &Driver) -> MutexGuard<'_, HashMap<Key, Arc<Session>>> {
    driver.explores.lock().unwrap_or_else(|e| e.into_inner())
}

// The session kept under `key`, unless there is none or it is closing.
pub fn open(driver: &Driver, key: Key) -> Option<Arc<Session>> {
    explores(driver)
        .get(&key)
        .filter(|s| !s.lock().closing)
        .cloned()
}

// One summary for each open session. A session with a parent is kept under two keys, so each is
// listed once.
pub fn list(driver: &Driver) -> Vec<Value> {
    let mut seen: Vec<*const Session> = Vec::new();
    let mut summaries: Vec<(Key, Value)> = Vec::new();
    for session in explores(driver).values() {
        let ptr = Arc::as_ptr(session);
        if seen.contains(&ptr) {
            continue;
        }
        seen.push(ptr);
        summaries.extend(session.summary());
    }
    summaries.sort_by_key(|(key, _)| match key {
        Key::Draft(n) => (0, u64::from(*n)),
        Key::Issue(n) => (1, *n),
    });
    summaries.into_iter().map(|(_, summary)| summary).collect()
}

// Ends the session kept under `key`, discarding its drafts. False when none is open.
pub fn close(driver: &Driver, key: Key) -> bool {
    let Some(session) = open(driver, key) else {
        return false;
    };
    session.close();
    true
}

// The session on #`number`, or an error while one is closing.
fn existing(driver: &Driver, number: u64) -> Result<Option<Arc<Session>>> {
    let Some(session) = explores(driver).get(&Key::Issue(number)).cloned() else {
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
    let mut breakdown = Breakdown::new(&outline);
    breakdown.title = issue.title.clone();
    breakdown.parent = Some(number);
    let filed = filed(ctx, number)?;
    let subject = format!(
        "The parent is GitHub issue #{number}:\n\n{}\n\nBegin by saying what you understand the issue to be and proposing a first breakdown, then ask what you need to know.",
        triage::issue_text_with_images(ctx, &issue)
    );
    let first = prompt(ctx, &subject, &breakdown, &filed)?;
    let state = State {
        breakdown,
        filed,
        ..State::default()
    };
    Ok(spawn(driver, Key::Issue(number), state, first))
}

// A new session with no issue behind it, opened on the person's idea when they gave one. Nothing
// is written to GitHub until it is first filed.
pub fn begin(driver: &Arc<Driver>, idea: Option<&str>) -> Result<Arc<Session>> {
    let draft = driver.drafts.fetch_add(1, Ordering::SeqCst) + 1;
    let breakdown = Breakdown::default();
    let mut subject = "There is no issue yet: factory creates the parent when the person first presses File and triage. Once the idea is clear, propose the parent's title with `set_title`.\n\n".to_string();
    let mut messages = Vec::new();
    match idea {
        Some(idea) => {
            subject.push_str(&format!("The person's idea:\n\n{idea}\n\nBegin by saying what you understand it to be and proposing a first breakdown, then ask what you need to know."));
            messages.push(json!({ "from": "you", "text": idea }));
        }
        None => subject
            .push_str("The person has not said what they want to build yet. Begin by asking them."),
    }
    let first = prompt(&driver.ctx, &subject, &breakdown, &[])?;
    let state = State {
        breakdown,
        messages,
        draft: Some(draft),
        ..State::default()
    };
    Ok(spawn(driver, Key::Draft(draft), state, first))
}

// Keeps the session under `key` and runs it on a thread of its own until it ends.
fn spawn(driver: &Arc<Driver>, key: Key, state: State, first: String) -> Arc<Session> {
    let (input, received) = mpsc::channel();
    let session = Arc::new(Session {
        state: Mutex::new(State {
            busy: true,
            ..state
        }),
        input,
    });
    // The GitHub calls before this run unlocked; were two requests racing, the first to get here
    // wins.
    {
        let mut explores = explores(driver);
        if let Some(session) = explores.get(&key) {
            return session.clone();
        }
        explores.insert(key, session.clone());
    }
    let (owner, ours) = (driver.clone(), session.clone());
    let thread = std::thread::spawn(move || {
        let ctx = &owner.ctx;
        let ran = || run(ctx, key, first, &ours, &received);
        let ran = match key {
            Key::Issue(number) => out::with_issue(number, ran),
            Key::Draft(_) => ran(),
        };
        if let Err(e) = ran {
            out::failed(&format!("{key}: {e:#}"));
        }
        explores(&owner).retain(|_, kept| !Arc::ptr_eq(kept, &ours));
    });
    driver.explored(thread);
    session
}

// Converses until the person closes the session or the agent stops, then writes the session to
// the ledger as one attempt: on the parent, or on issue 0 when the exploration was never filed.
fn run(
    ctx: &Ctx,
    key: Key,
    prompt: String,
    session: &Session,
    input: &Receiver<Input>,
) -> Result<()> {
    let transcript = match key {
        Key::Issue(number) => {
            let attempt = bot::next_attempt(ctx, number)?;
            ctx.project
                .transcript(number, &format!("{attempt}-explore"))?
        }
        // Draft keys start again with fx ui, so the start time keeps transcripts apart.
        Key::Draft(_) => {
            let secs = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
            ctx.project.transcript(key, &format!("{secs}-explore"))?
        }
    };
    session.lock().transcript = Some(transcript.clone());
    let tier = bot::tier(ctx, Role::Explorer);
    let started = Instant::now();
    let doing = |title: &str| session.lock().activity = Some(title.to_string());
    let (model, reply) = bot::first_model(ctx, tier, |agent, name, model| {
        session.lock().model = model.to_string();
        acp::converse(
            agent,
            name,
            &ctx.project.root,
            &transcript,
            prompt.clone(),
            roles::get(Role::Explorer).read_only,
            Some(&doing),
            |reply| session.answered(ctx, reply, input),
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
    let job = Job {
        issue: session.lock().breakdown.parent.unwrap_or(0),
        role: Role::Explorer,
        stage: Stage::Explore,
        tier,
        cwd: &ctx.project.root,
        prompt,
        commit: None,
    };
    let attempt = bot::next_attempt(ctx, job.issue)?;
    bot::end_attempt(ctx, &job, attempt, model, started, ended, &spent)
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
    subject: &str,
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
            ("skills", &bot::skill_list(ctx, Role::Explorer)?),
            ("subject", subject),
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
            .apply(
                &reply(json!([
                    add("next", "One"),
                    { "tool": "move_issue", "id": "d1", "list": "later", "position": 0 },
                ])),
                &[],
            )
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
            .apply(
                &reply(json!([
                    add("next", "One"),
                    { "tool": "remove_issue", "id": "d1" },
                    add("next", "Two"),
                ])),
                &[],
            )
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
            .apply(&reply(json!([add("later", "New")])), &[])
            .unwrap();
        assert_eq!(ids(&breakdown.later), ["l1", "l2"]);
    }

    #[test]
    fn a_position_places_the_item_and_one_past_the_end_appends() {
        let mut breakdown = Breakdown::default();
        breakdown
            .apply(
                &reply(json!([
                    add("next", "A"),
                    add("next", "B"),
                    { "tool": "add_issue", "list": "next", "title": "C", "position": 0 },
                    { "tool": "move_issue", "id": "d1", "list": "next", "position": 9 },
                ])),
                &[],
            )
            .unwrap();
        assert_eq!(ids(&breakdown.next), ["d3", "d2", "d1"]);
        assert_eq!(breakdown.next[0].summary.as_deref(), Some(""));
    }

    #[test]
    fn a_later_line_moved_to_next_becomes_a_draft() {
        let mut breakdown = Breakdown::default();
        breakdown
            .apply(
                &reply(json!([
                    add("later", "A"),
                    { "tool": "move_issue", "id": "l1", "list": "next" },
                    { "tool": "edit_issue", "id": "d1", "summary": "now", "note": "first" },
                ])),
                &[],
            )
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
            .apply(
                &reply(json!([
                    { "tool": "remove_issue", "id": "d9" },
                    { "tool": "edit_issue", "id": "#147", "title": "x" },
                    add("next", "One"),
                    { "tool": "set_outline", "outcome": "Done", "decided": ["a"] },
                ])),
                &[],
            )
            .unwrap();
        assert_eq!(applied.refused, ["there is no d9", "there is no #147"]);
        assert_eq!(ids(&breakdown.next), ["d1"]);
        assert_eq!(
            (breakdown.outcome.as_str(), breakdown.decided.len()),
            ("Done", 1)
        );
    }

    fn sub(number: u64, state: &'static str) -> (Issue, &'static str) {
        let issue = serde_json::from_value(json!({
            "number": number, "title": "t", "url": "u", "labels": [],
        }))
        .unwrap();
        (issue, state)
    }

    fn act(breakdown: &mut Breakdown, actions: Value, filed: &Filed) -> Applied {
        breakdown.apply(&reply(actions), filed).unwrap()
    }

    #[test]
    fn a_later_line_may_be_added_edited_reordered_promoted_and_removed() {
        let mut breakdown = Breakdown::default();
        let applied = act(
            &mut breakdown,
            json!([
                add("later", "A"),
                add("later", "B"),
                { "tool": "edit_issue", "id": "l1", "title": "A2", "note": "n" },
                { "tool": "move_issue", "id": "l2", "list": "later", "position": 0 },
                { "tool": "move_issue", "id": "l1", "list": "next" },
                { "tool": "remove_issue", "id": "l2" },
            ]),
            &[],
        );
        assert!(applied.refused.is_empty(), "{:?}", applied.refused);
        assert!(breakdown.later.is_empty());
        assert_eq!(breakdown.next[0].title, "A2");
    }

    #[test]
    fn a_draft_may_be_edited_and_removed() {
        let mut breakdown = Breakdown::default();
        let applied = act(
            &mut breakdown,
            json!([
                add("next", "A"),
                add("next", "B"),
                { "tool": "edit_issue", "id": "d1", "summary": "new" },
                { "tool": "remove_issue", "id": "d2" },
            ]),
            &[],
        );
        assert!(applied.refused.is_empty());
        assert_eq!(ids(&breakdown.next), ["d1"]);
        assert_eq!(breakdown.next[0].summary.as_deref(), Some("new"));
    }

    #[test]
    fn a_waiting_filed_sub_issue_may_be_edited_and_removed_as_pending() {
        let filed = [sub(147, "waiting"), sub(148, "waiting")];
        let mut breakdown = Breakdown::default();
        let applied = act(
            &mut breakdown,
            json!([
                { "tool": "edit_issue", "id": "#147", "title": "New" },
                { "tool": "edit_issue", "id": "#147", "summary": "Body" },
                { "tool": "edit_issue", "id": "#148", "title": "Gone" },
                { "tool": "remove_issue", "id": "#148" },
            ]),
            &filed,
        );
        assert!(applied.refused.is_empty(), "{:?}", applied.refused);
        assert_eq!(
            breakdown.edits[&147],
            Edit {
                title: Some("New".into()),
                body: Some("Body".into())
            }
        );
        assert!(!breakdown.edits.contains_key(&148));
        assert_eq!(breakdown.removals.iter().collect::<Vec<_>>(), [&148]);
    }

    #[test]
    fn a_sub_issue_removed_stays_unedited() {
        let filed = [sub(147, "waiting")];
        let mut breakdown = Breakdown::default();
        let applied = act(
            &mut breakdown,
            json!([
                { "tool": "remove_issue", "id": "#147" },
                { "tool": "edit_issue", "id": "#147", "title": "x" },
            ]),
            &filed,
        );
        assert_eq!(applied.refused, ["#147 is being removed"]);
        assert!(breakdown.edits.is_empty());
        assert_eq!(breakdown.removals.iter().collect::<Vec<_>>(), [&147]);
    }

    #[test]
    fn a_queued_running_or_merged_sub_issue_is_refused_with_its_state() {
        let filed = [sub(1, "queued"), sub(2, "running"), sub(3, "merged")];
        let mut breakdown = Breakdown::default();
        let applied = act(
            &mut breakdown,
            json!([
                { "tool": "edit_issue", "id": "#1", "title": "x" },
                { "tool": "remove_issue", "id": "#2" },
                { "tool": "edit_issue", "id": "#3", "title": "x" },
                { "tool": "move_issue", "id": "#1", "list": "later" },
            ]),
            &filed,
        );
        assert_eq!(
            applied.refused[..3],
            ["#1 is queued", "#2 is running", "#3 is merged"]
        );
        assert_eq!(applied.refused.len(), 4);
        assert!(breakdown.edits.is_empty() && breakdown.removals.is_empty());
    }

    #[test]
    fn a_sub_issue_closed_without_merging_is_unknown() {
        let mut breakdown = Breakdown::default();
        let applied = act(
            &mut breakdown,
            json!([{ "tool": "edit_issue", "id": "#147", "title": "x" }]),
            &[],
        );
        assert_eq!(applied.refused, ["there is no #147"]);
    }

    #[test]
    fn the_last_title_proposed_is_kept_trimmed() {
        let mut breakdown = Breakdown::default();
        let applied = act(
            &mut breakdown,
            json!([
                { "tool": "set_title", "title": "Plan big features" },
                { "tool": "set_title", "title": " Plan big features with the explorer " },
            ]),
            &[],
        );
        assert!(applied.refused.is_empty(), "{:?}", applied.refused);
        assert_eq!(breakdown.title, "Plan big features with the explorer");
    }

    #[test]
    fn a_blank_long_or_late_title_is_refused_and_the_rest_apply() {
        let mut breakdown = Breakdown::default();
        let applied = act(
            &mut breakdown,
            json!([
                { "tool": "set_title", "title": "Kept" },
                { "tool": "set_title", "title": "  " },
                { "tool": "set_title", "title": "x".repeat(257) },
                add("next", "One"),
            ]),
            &[],
        );
        assert_eq!(
            applied.refused,
            [
                "the title is blank",
                "the title is over 256 characters, GitHub's limit"
            ]
        );
        assert_eq!(
            (breakdown.title.as_str(), breakdown.next.len()),
            ("Kept", 1)
        );

        breakdown.parent = Some(170);
        let applied = act(
            &mut breakdown,
            json!([{ "tool": "set_title", "title": "Renamed" }]),
            &[],
        );
        assert_eq!(
            applied.refused,
            ["#170 exists, so its title is on GitHub and only the person changes it"]
        );
        assert_eq!(breakdown.title, "Kept");
    }

    #[test]
    fn a_missing_or_malformed_block_applies_nothing() {
        let mut breakdown = Breakdown::default();
        assert_eq!(
            breakdown.apply("No block.", &[]).unwrap_err(),
            "no fenced json block"
        );
        let unknown = reply(json!([add("next", "One"), { "tool": "file_issue" }]));
        assert!(breakdown.apply(&unknown, &[]).is_err());
        assert!(
            breakdown
                .apply("```json\n{\"actions\": [\n```", &[])
                .is_err()
        );
        assert!(breakdown.next.is_empty());
    }
}
