use crate::gh::{Issue, NEEDS_YOU, Phase};
use crate::log::{self, Event};
use crate::{Ctx, drive, out, triage};
use anyhow::Result;
use serde::Serialize;
use std::collections::HashMap;

#[derive(PartialEq, Eq, Serialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    NeedsYou,
    InFlight,
    Queued,
    Rest,
}

#[derive(Serialize)]
pub struct Record {
    pub number: u64,
    pub title: String,
    pub kind: Option<&'static str>,
    pub phase: Option<&'static str>,
    pub needs_you: bool,
    pub cost: f64,
    pub pull_request: Option<String>,
}

struct Row {
    record: Record,
    standing: Standing,
    status: String,
}

const HEADER: [&str; 5] = ["#", "KIND", "STAGE", "TITLE", "COST"];
const WIDTHS: [usize; 5] = [5, 12, 15, 40, 7];

pub fn list(ctx: &Ctx, closed: bool, json: bool) -> Result<()> {
    let rows = if closed {
        closed_rows(ctx)?
    } else {
        open_rows(ctx)?
    };
    if json {
        let records: Vec<&Record> = rows.iter().map(|row| &row.record).collect();
        return out::json(&records);
    }
    out::row(&HEADER.map(String::from), &WIDTHS, "", false);
    for row in &rows {
        out::row(
            &row.record.cells(),
            &WIDTHS,
            &row.status,
            row.standing == Standing::NeedsYou,
        );
    }
    Ok(())
}

impl Record {
    pub fn new(ctx: &Ctx, issue: &Issue, events: &[Event], cost: f64) -> (Self, Standing, String) {
        let (standing, status) = standing(ctx, issue, events);
        let record = Record {
            number: issue.number,
            title: issue.title.clone(),
            kind: issue.kind(),
            phase: issue.phase().map(Phase::name),
            needs_you: standing == Standing::NeedsYou,
            cost,
            pull_request: drive::current(ctx, events).and_then(|change| change.pull),
        };
        (record, standing, status)
    }

    fn cells(&self) -> [String; 5] {
        [
            self.number.to_string(),
            self.kind.unwrap_or_default().to_string(),
            self.phase.unwrap_or_default().to_string(),
            self.title.clone(),
            if self.cost > 0.0 {
                format!("${:.2}", self.cost)
            } else {
                String::new()
            },
        ]
    }
}

pub fn newest_first(issues: &mut [Issue]) {
    issues.sort_by_key(|issue| std::cmp::Reverse(issue.number));
}

fn open_rows(ctx: &Ctx) -> Result<Vec<Row>> {
    let events = events_by_issue(ctx)?;
    let spent = spent_by_issue(ctx)?;
    let mut issues = ctx.gh.list("open")?;
    newest_first(&mut issues);
    Ok(issues
        .iter()
        .map(|issue| {
            let history = events.get(&issue.number).map_or(&[][..], Vec::as_slice);
            let cost = spent.get(&issue.number).copied().unwrap_or_default();
            let (record, standing, status) = Record::new(ctx, issue, history, cost);
            Row {
                record,
                standing,
                status,
            }
        })
        .collect())
}

fn closed_rows(ctx: &Ctx) -> Result<Vec<Row>> {
    let spent = spent_by_issue(ctx)?;
    let mut issues = ctx.gh.list("closed")?;
    newest_first(&mut issues);
    Ok(issues
        .into_iter()
        .map(|issue| Row {
            record: Record {
                number: issue.number,
                kind: issue.kind(),
                phase: issue.phase().map(Phase::name),
                needs_you: false,
                cost: spent.get(&issue.number).copied().unwrap_or_default(),
                pull_request: None,
                title: issue.title,
            },
            standing: Standing::Rest,
            status: String::new(),
        })
        .collect())
}

pub fn spent_by_issue(ctx: &Ctx) -> Result<HashMap<u64, f64>> {
    let mut spent: HashMap<u64, f64> = HashMap::new();
    for cost in ctx.log.costs()? {
        *spent.entry(cost.issue).or_default() += cost.usd;
    }
    Ok(spent)
}

pub fn events_by_issue(ctx: &Ctx) -> Result<HashMap<u64, Vec<Event>>> {
    let mut events: HashMap<u64, Vec<Event>> = HashMap::new();
    for record in ctx.log.records()? {
        events.entry(record.issue).or_default().push(record.event);
    }
    Ok(events)
}

pub fn untriaged(ctx: &Ctx) -> Result<Vec<u64>> {
    let events = events_by_issue(ctx)?;
    let mut issues = ctx.gh.list("open")?;
    newest_first(&mut issues);
    Ok(issues
        .iter()
        .filter(|issue| {
            let history = events.get(&issue.number).map_or(&[][..], Vec::as_slice);
            waiting_for_triage(issue, history)
        })
        .map(|issue| issue.number)
        .collect())
}

fn waiting_for_triage(issue: &Issue, events: &[Event]) -> bool {
    !issue.has(NEEDS_YOU)
        && !log::live(events)
        && issue.phase() != Some(Phase::Queued)
        && verdict_basis(events).is_none()
        && !triaged_on_github(issue)
}

fn verdict_basis(events: &[Event]) -> Option<&String> {
    events.iter().rev().find_map(|e| match e {
        Event::Triaged { basis, .. } => Some(basis),
        _ => None,
    })
}

fn triaged_on_github(issue: &Issue) -> bool {
    issue.body.trim_start().starts_with(triage::MARKER)
        || issue.phase().is_some()
        || issue.has("duplicate")
        || issue.has("wontfix")
}

pub fn standing(ctx: &Ctx, issue: &Issue, events: &[Event]) -> (Standing, String) {
    let n = issue.number;
    if issue.has(NEEDS_YOU) {
        let command = if issue.phase() == Some(Phase::ReadyToMerge) {
            "fx merge"
        } else {
            "fx go"
        };
        return (Standing::NeedsYou, format!("needs you · {command} {n}"));
    }
    if log::live(events) {
        let status = if issue.phase() == Some(Phase::Failed) {
            format!("failed · fx go {n}")
        } else if ctx.project.driven(n) {
            "running".into()
        } else {
            format!("stopped · fx go {n}")
        };
        return (Standing::InFlight, status);
    }
    if issue.phase() == Some(Phase::Queued) {
        return (Standing::Queued, format!("fx go {n}"));
    }
    let status = match verdict_basis(events) {
        None if triaged_on_github(issue) => String::new(),
        None => format!("not triaged · fx triage {n}"),
        Some(basis) if *basis != triage::basis(issue) => format!("stale · fx triage {n}"),
        Some(_) => String::new(),
    };
    (Standing::Rest, status)
}
