use crate::change::Next;
use crate::gh::Phase;
use crate::log::{Event, Record};
use crate::ui::Driver;
use crate::{Ctx, drive, issues, log};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;
use tiny_http::Method;

pub fn handle(driver: &Arc<Driver>, method: &Method, path: &str) -> Result<Option<Value>> {
    let ctx = &driver.ctx;
    let parts: Vec<&str> = path.trim_start_matches("/api/").split('/').collect();
    let value = match (method, parts.as_slice()) {
        (Method::Get, ["issues"]) => list(ctx)?,
        (Method::Post, ["issues", n, "queue"]) => {
            let n = number(n)?;
            if log::live(&ctx.log.events(n)?) {
                bail!("#{n} already has a change; `fx go {n}` continues it");
            }
            ctx.gh.label(n, Some(Phase::Queued), false, &[], &[])?;
            driver.requeue(n);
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
        (Method::Get, ["runs"]) => runs(driver)?,
        (Method::Post, ["runs", n, "resume"]) => {
            driver.start(number(n)?)?;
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

fn number(text: &str) -> Result<u64> {
    text.parse()
        .map_err(|_| anyhow::anyhow!("`{text}` is not an issue number"))
}

fn list(ctx: &Ctx) -> Result<Value> {
    let events = issues::events_by_issue(ctx)?;
    let mut rows: Vec<(issues::Standing, Value)> = Vec::new();
    for issue in ctx.gh.list("open")? {
        let history = events.get(&issue.number).map_or(&[][..], Vec::as_slice);
        let (standing, _) = issues::standing(ctx, &issue, history);
        let mut row = serde_json::to_value(&issue)?;
        row["standing"] = json!(standing);
        row["phase"] = json!(issue.phase().map(Phase::name));
        row["live"] = json!(log::live(history));
        rows.push((standing, row));
    }
    rows.sort_by_key(|(standing, row)| (*standing, row["number"].as_u64()));
    let issues: Vec<Value> = rows.into_iter().map(|(_, row)| row).collect();
    Ok(json!({ "repo": ctx.project.repo, "issues": issues }))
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
                "attempts": attempts(&records[since..]),
                "usd": usd,
            }),
        ));
    }
    runs.sort_by_key(|(later, run)| (*later, run["number"].as_u64()));
    let runs: Vec<Value> = runs.into_iter().map(|(_, run)| run).collect();
    Ok(json!({ "limit": driver.limit(), "running": driver.running().len(), "runs": runs }))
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
