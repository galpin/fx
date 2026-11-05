use crate::change::Next;
use crate::drive::Decision;
use crate::explore::Key;
use crate::gh::{Issue, Phase};
use crate::git::git;
use crate::log::{Event, Record};
use crate::report::Question;
use crate::ui::Driver;
use crate::{Ctx, drive, explore, issues, log, parent, shell, triage};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use tiny_http::Method;

pub fn handle(
    driver: &Arc<Driver>,
    method: &Method,
    path: &str,
    body: &str,
) -> Result<Option<Value>> {
    let ctx = &driver.ctx;
    let parts: Vec<&str> = path.trim_start_matches("/api/").split('/').collect();
    let value = match (method, parts.as_slice()) {
        (Method::Get, ["issues"]) => list(ctx)?,
        (Method::Get, ["project"]) => {
            let root = &ctx.project.root;
            json!({
                "repo": ctx.project.repo,
                "branch": git(root, &["branch", "--show-current"])?,
                "path": shown(root),
            })
        }
        (Method::Post, ["issues"]) => {
            let body = parse(body);
            let Some(title) = body["title"]
                .as_str()
                .map(str::trim)
                .filter(|t| !t.is_empty())
            else {
                bail!("`title` is needed");
            };
            let text = body["body"].as_str().unwrap_or("");
            json!({ "number": ctx.gh.create_issue(title, text)? })
        }
        (Method::Post, ["issues", n, "queue"]) => {
            let n = number(n)?;
            if log::live(&ctx.log.events(n)?) {
                bail!("#{n} already has a change; `fx go {n}` continues it");
            }
            if ctx.gh.view(n)?.phase() == Some(Phase::Parent) {
                return Err(parent::refusal(n, &[]));
            }
            ctx.gh.label(n, Some(Phase::Queued), false, &[], &[])?;
            driver.requeue(n);
            json!({})
        }
        (Method::Post, ["issues", n, "yolo"]) => {
            let n = number(n)?;
            if log::live(&ctx.log.events(n)?) {
                bail!("#{n} already has a change; `fx go {n}` continues it");
            }
            if ctx.gh.view(n)?.phase() == Some(Phase::Parent) {
                return Err(parent::refusal(n, &[]));
            }
            driver.run(n, move |ctx| drive::go(ctx, n, false, false, true, false))?;
            json!({})
        }
        (Method::Post, ["issues", n, "triage"]) => {
            triage::triage(ctx, number(n)?)?;
            json!({})
        }
        (Method::Delete, ["issues", n, "queue"]) => {
            let n = number(n)?;
            if log::live(&ctx.log.events(n)?) {
                bail!("#{n} has a live change; drop it with `fx drop {n}`");
            }
            if ctx.gh.view(n)?.phase() != Some(Phase::Queued) {
                bail!("#{n} is not queued");
            }
            ctx.gh.label(n, None, false, &[], &[])?;
            json!({})
        }
        (Method::Delete, ["issues", n]) => {
            drive::close(ctx, number(n)?)?;
            json!({})
        }
        (Method::Post, ["issues", n]) => {
            let n = number(n)?;
            let body = parse(body);
            if let Some(title) = body["title"]
                .as_str()
                .map(str::trim)
                .filter(|t| !t.is_empty())
            {
                ctx.gh.edit_title(n, title)?;
            }
            if let Some(text) = body["body"].as_str().filter(|t| !t.trim().is_empty()) {
                ctx.gh.edit_body(n, text)?;
            }
            json!({})
        }
        (Method::Post, ["issues", n, "comments"]) => {
            let n = number(n)?;
            let body = parse(body);
            let Some(text) = body["body"]
                .as_str()
                .map(str::trim)
                .filter(|t| !t.is_empty())
            else {
                bail!("`body` is needed");
            };
            ctx.gh.comment(n, text)?;
            json!({})
        }
        (Method::Post, ["issues", n, "answers"]) => {
            let n = number(n)?;
            let questions = latest_questions(&ctx.log.events(n)?);
            let body = parse(body);
            let strings = |key: &str| -> Vec<String> {
                body[key]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(Value::as_str)
                            .map(str::trim)
                            .map(String::from)
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let answers = strings("answers");
            let asked = strings("questions");
            let current: Vec<&str> = questions.iter().map(|q| q.question.trim()).collect();
            if answers.is_empty() || answers.len() != questions.len() || asked != current {
                bail!("the questions on #{n} have changed; reload the page for the current ones");
            }
            if answers.iter().any(String::is_empty) {
                bail!("every question needs an answer");
            }
            ctx.gh
                .comment(n, &triage::answers_comment(&questions, &answers))?;
            json!({})
        }
        (Method::Post, ["issues", n, "explore"]) => explore::start(driver, number(n)?)?.state(),
        (_, ["issues", n, "explore", rest @ ..]) => {
            return exploration(driver, method, Key::Issue(number(n)?), rest, body);
        }
        (Method::Get, ["explore"]) => json!(explore::list(driver)),
        (Method::Post, ["explore"]) => {
            let body = parse(body);
            let idea = body["idea"]
                .as_str()
                .map(str::trim)
                .filter(|t| !t.is_empty());
            explore::begin(driver, idea)?.state()
        }
        (_, ["explore", key, rest @ ..]) => {
            let Some(draft) = key.strip_prefix('d').and_then(|d| d.parse().ok()) else {
                return Ok(None);
            };
            return exploration(driver, method, Key::Draft(draft), rest, body);
        }
        (Method::Get, ["runs"]) => runs(driver)?,
        (Method::Get, ["runs", n, "spec"]) => spec(ctx, number(n)?)?,
        (Method::Get, ["runs", n, "diff"]) => diff(ctx, number(n)?)?,
        (Method::Post, ["shell"]) => {
            driver.shells.open(shell::PROJECT, &ctx.project.root)?;
            json!({ "path": shown(&ctx.project.root) })
        }
        (Method::Post, ["shell", "input"]) => {
            let body = parse(body);
            let Some(data) = body["data"].as_str() else {
                bail!("`data` is needed");
            };
            driver.shells.write(shell::PROJECT, data)?;
            json!({})
        }
        (Method::Post, ["shell", "resize"]) => {
            let body = parse(body);
            driver
                .shells
                .resize(shell::PROJECT, size(&body, "cols")?, size(&body, "rows")?)?;
            json!({})
        }
        (Method::Post, ["runs", n, "shell"]) => {
            let n = number(n)?;
            let (_, worktree) = drive::live_worktree(ctx, n, " to open a shell in")?;
            driver.shells.open(n, &worktree)?;
            json!({ "path": shown(&worktree) })
        }
        (Method::Post, ["runs", n, "shell", "input"]) => {
            let body = parse(body);
            let Some(data) = body["data"].as_str() else {
                bail!("`data` is needed");
            };
            driver.shells.write(number(n)?, data)?;
            json!({})
        }
        (Method::Post, ["runs", n, "shell", "resize"]) => {
            let body = parse(body);
            driver
                .shells
                .resize(number(n)?, size(&body, "cols")?, size(&body, "rows")?)?;
            json!({})
        }
        (Method::Post, ["runs", n, "resume"]) => {
            driver.start(number(n)?)?;
            json!({})
        }
        (Method::Post, ["runs", n, "decide"]) => {
            let n = number(n)?;
            let body = parse(body);
            let text = |key: &str| body[key].as_str().unwrap_or("").trim().to_string();
            let needs = |key: &str| -> Result<String> {
                let value = text(key);
                if value.is_empty() {
                    bail!("`{key}` is needed");
                }
                Ok(value)
            };
            let decision = match body["action"].as_str().unwrap_or("") {
                "approve" => Decision::Approve,
                "revise" => Decision::Revise(needs("notes")?),
                "resume" => Decision::Resume(needs("notes")?),
                "drop" => Decision::Drop,
                "go_on" => Decision::GoOn(text("notes")),
                "answer" => Decision::Answer(needs("answer")?),
                "message" => Decision::Message(needs("message")?),
                "merge" => Decision::Merge,
                other => bail!(
                    "`{other}` is not a decision; use approve, revise, resume, drop, go_on, answer, message or merge"
                ),
            };
            match decision {
                Decision::Merge => {
                    // Refused here so the page hears it; the thread checks again under the lock.
                    let events = ctx.log.events(n)?;
                    let next = drive::current(ctx, &events)
                        .filter(|_| log::live(&events))
                        .map(|c| c.next);
                    if !matches!(next, Some(Next::Merge | Next::Merging)) {
                        bail!("cannot merge #{n}: it is not ready to merge");
                    }
                    driver.run(n, move |ctx| drive::decide(ctx, n, Decision::Merge))?
                }
                Decision::Drop | Decision::Message(_) => drive::decide(ctx, n, decision)?,
                _ => {
                    drive::decide(ctx, n, decision)?;
                    driver.start(n)?;
                }
            }
            json!({})
        }
        (Method::Post, ["limit", n]) => {
            driver.set_limit(number(n)? as usize);
            json!({ "limit": driver.limit() })
        }
        _ => return Ok(None),
    };
    Ok(Some(value))
}

// The routes under a session's `/api/issues/{n}/explore` or `/api/explore/{key}`.
fn exploration(
    driver: &Arc<Driver>,
    method: &Method,
    key: Key,
    rest: &[&str],
    body: &str,
) -> Result<Option<Value>> {
    if let (Method::Delete, []) = (method, rest) {
        return Ok(explore::close(driver, key).then(|| json!({})));
    }
    let Some(session) = explore::open(driver, key) else {
        return Ok(None);
    };
    let value = match (method, rest) {
        (Method::Get, []) => session.state(),
        (Method::Post, ["messages"]) => {
            let body = parse(body);
            let Some(text) = body["text"]
                .as_str()
                .map(str::trim)
                .filter(|t| !t.is_empty())
            else {
                bail!("`text` is needed");
            };
            session.send(text)?;
            json!({})
        }
        (Method::Post, ["file"]) => {
            session.file(driver)?;
            json!({})
        }
        _ => return Ok(None),
    };
    Ok(Some(value))
}

fn parse(body: &str) -> Value {
    serde_json::from_str(body).unwrap_or_default()
}

fn size(body: &Value, key: &str) -> Result<u16> {
    match body[key].as_u64() {
        Some(v) if (1..=u16::MAX as u64).contains(&v) => Ok(v as u16),
        _ => bail!("`{key}` is needed"),
    }
}

fn number(text: &str) -> Result<u64> {
    text.parse()
        .map_err(|_| anyhow::anyhow!("`{text}` is not an issue number"))
}

fn yolo(events: &[Event]) -> bool {
    matches!(
        log::current(events).first(),
        Some(Event::Started { yolo: true, .. })
    )
}

fn list(ctx: &Ctx) -> Result<Value> {
    let events = issues::events_by_issue(ctx)?;
    let mut open = ctx.gh.list("open")?;
    issues::newest_first(&mut open);
    let costs = ctx.log.costs()?;
    let mut rows: Vec<Value> = Vec::new();
    let mut part_of: BTreeMap<u64, u64> = BTreeMap::new();
    for issue in open {
        let history = events.get(&issue.number).map_or(&[][..], Vec::as_slice);
        let (standing, _) = issues::standing(ctx, &issue, history);
        let mut row = serde_json::to_value(&issue)?;
        row["standing"] = json!(standing);
        row["phase"] = json!(issue.phase().map(Phase::name));
        row["live"] = json!(log::live(history));
        row["yolo"] = json!(yolo(history));
        row["decision"] = json!(log::decision(history));
        row["questions"] = json!(if issue.phase() == Some(Phase::NeedsInfo) {
            latest_questions(history)
        } else {
            Vec::new()
        });
        if issue.phase() == Some(Phase::Parent) {
            let (parent, children) = parent_row(ctx, &issue, &events, &costs)?;
            part_of.extend(children.into_iter().map(|child| (child, issue.number)));
            row["parent"] = parent;
        }
        rows.push(row);
    }
    for row in &mut rows {
        let child = row["number"].as_u64().unwrap_or_default();
        if let Some(parent) = part_of.get(&child) {
            row["partOf"] = json!(parent);
        }
    }
    Ok(json!({ "repo": ctx.project.repo, "issues": rows }))
}

// The parent's block for its row, and the numbers of its sub-issues.
fn parent_row(
    ctx: &Ctx,
    issue: &Issue,
    events: &HashMap<u64, Vec<Event>>,
    costs: &[log::Cost],
) -> Result<(Value, Vec<u64>)> {
    let outline = parent::parse(&issue.body).ok();
    let subs: Vec<(Issue, Vec<Event>)> = ctx
        .gh
        .sub_issues(issue.number)?
        .into_iter()
        .map(|sub| {
            let history = events.get(&sub.number).cloned().unwrap_or_default();
            (sub, history)
        })
        .collect();
    let later = outline.as_ref().map_or(&[][..], |o| &o.later);
    let status = parent::status(&subs, later.len(), false);
    let numbers: Vec<u64> = subs.iter().map(|(sub, _)| sub.number).collect();
    let usd: f64 = costs
        .iter()
        .filter(|c| c.issue == issue.number || numbers.contains(&c.issue))
        .map(|c| c.usd)
        .sum();
    let sub_issues: Vec<Value> = subs
        .iter()
        .filter_map(|(sub, history)| {
            let state = parent::state(sub, history)?;
            Some(json!({
                "number": sub.number,
                "title": sub.title,
                "state": state,
                "phase": sub.phase().map(Phase::name),
            }))
        })
        .collect();
    let later: Vec<Value> = later
        .iter()
        .map(|l| json!({ "title": l.title, "note": l.note }))
        .collect();
    let open = subs
        .iter()
        .filter(|(sub, _)| sub.closed_at.is_none())
        .map(|(sub, _)| sub.number)
        .collect();
    let parent = json!({
        "subIssues": sub_issues,
        "later": later,
        "outline": {
            "outcome": outline.as_ref().map_or("", |o| &o.outcome),
            "decided": outline.as_ref().map_or(&[][..], |o| &o.decided),
        },
        "status": status.to_string(),
        "usd": usd,
    });
    Ok((parent, open))
}

fn latest_questions(events: &[Event]) -> Vec<Question> {
    events
        .iter()
        .rev()
        .find_map(|e| match e {
            Event::Triaged { verdict, .. } => Some(verdict.questions.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

fn runs(driver: &Arc<Driver>) -> Result<Value> {
    let ctx = &driver.ctx;
    let mut by_issue: BTreeMap<u64, Vec<Record>> = BTreeMap::new();
    for record in ctx.log.records()? {
        by_issue.entry(record.issue).or_default().push(record);
    }
    let costs = ctx.log.costs()?;
    let mut runs: Vec<(bool, Value)> = Vec::new();
    for (number, records) in by_issue {
        let events: Vec<Event> = records.iter().map(|r| r.event.clone()).collect();
        if !log::live(&events) {
            continue;
        }
        let Some(change) = drive::current(ctx, &events) else {
            continue;
        };
        let (step, lane, stop) = change.next.name();
        let detail = match &change.next {
            Next::Approve => json!(change.summary),
            Next::Ask { question } => json!(question),
            Next::Merge => json!(change.message),
            Next::Failed { reason } => json!(reason),
            _ => Value::Null,
        };
        let since = records.len() - log::current(&events).len();
        let needs_you = stop.is_some();
        let usd: f64 = costs
            .iter()
            .filter(|c| c.issue == number)
            .map(|c| c.usd)
            .sum();
        runs.push((
            !needs_you,
            json!({
                "number": number,
                "branch": change.branch,
                "proposal": change.proposal,
                "summary": change.summary,
                "pull": change.pull,
                "step": step,
                "lane": lane,
                "stop": stop,
                "detail": detail,
                "driven": driver.driving(number),
                "yolo": yolo(&events),
                "decision": log::decision(&events),
                "attempts": attempts(&records[since..]),
                "usd": usd,
            }),
        ));
    }
    runs.sort_by_key(|(later, run)| (*later, run["number"].as_u64()));
    let runs: Vec<Value> = runs.into_iter().map(|(_, run)| run).collect();
    Ok(json!({ "limit": driver.limit(), "running": driver.running().len(), "runs": runs }))
}

fn spec(ctx: &Ctx, number: u64) -> Result<Value> {
    let events = ctx.log.events(number)?;
    let change = drive::current(ctx, &events).filter(|_| log::live(&events));
    let Some(proposal) = change.and_then(|c| c.proposal) else {
        return Ok(json!({ "files": [] }));
    };
    let root = ctx
        .project
        .worktree(number)
        .join("openspec/changes")
        .join(&proposal);
    let mut files = Vec::new();
    let mut dirs = vec![root.clone()];
    while let Some(dir) = dirs.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            // The entry's own type, so a symlink the bot left is neither followed nor read.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                dirs.push(path);
            } else if kind.is_file()
                && let Ok(text) = std::fs::read_to_string(&path)
            {
                let name = path.strip_prefix(&root)?.to_string_lossy().to_string();
                files.push(json!({ "path": name, "text": text }));
            }
        }
    }
    Ok(json!({ "proposal": proposal, "files": files }))
}

fn diff(ctx: &Ctx, number: u64) -> Result<Value> {
    let (base, worktree) = drive::live_worktree(ctx, number, " to diff")?;
    let fork = git(&worktree, &["merge-base", &base, "HEAD"])?;
    let text = git(&worktree, &["diff", &fork])?;
    // The file written last, for the page to follow the bot; the log does not say which.
    let recent = git(&worktree, &["diff", "--name-only", &fork])?
        .lines()
        .filter_map(|path| {
            let modified = std::fs::metadata(worktree.join(path))
                .ok()?
                .modified()
                .ok()?;
            Some((modified, path.to_string()))
        })
        .max()
        .map(|(_, path)| path);
    Ok(json!({ "diff": text, "recent": recent }))
}

// The path as a shell prompt would show it.
fn shown(path: &std::path::Path) -> String {
    match std::env::var("HOME")
        .ok()
        .and_then(|home| path.strip_prefix(home).ok())
    {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

fn attempts(records: &[Record]) -> Vec<Value> {
    let mut attempts: Vec<Value> = Vec::new();
    for record in records {
        match &record.event {
            Event::AttemptStarted {
                attempt,
                stage,
                role,
                model,
            } => attempts.push(json!({
                "attempt": attempt, "stage": stage, "role": role, "model": model, "at": record.at,
            })),
            Event::AttemptEnded {
                attempt,
                outcome,
                summary,
                usd,
                secs,
                ..
            } => {
                if let Some(open) = attempts.iter_mut().find(|a| a["attempt"] == *attempt) {
                    open["outcome"] = json!(outcome);
                    open["summary"] = json!(summary);
                    open["usd"] = json!(usd);
                    open["secs"] = json!(secs);
                }
            }
            _ => {}
        }
    }
    attempts
}
