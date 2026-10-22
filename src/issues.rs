use crate::gh::{Issue, NEEDS_YOU, Phase};
use crate::log::{self, Event};
use crate::report::Kind;
use crate::{Ctx, out, triage};
use anyhow::Result;
use std::collections::HashMap;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Standing {
    NeedsYou,
    InFlight,
    Queued,
    Rest,
}

struct Row {
    standing: Standing,
    number: u64,
    cells: [String; 5],
    status: String,
}

const HEADER: [&str; 5] = ["#", "KIND", "STAGE", "TITLE", "COST"];
const WIDTHS: [usize; 5] = [5, 12, 15, 40, 7];

pub fn list(ctx: &Ctx) -> Result<()> {
    let events = events_by_issue(ctx)?;
    let mut spent: HashMap<u64, f64> = HashMap::new();
    for cost in ctx.log.costs()? {
        *spent.entry(cost.issue).or_default() += cost.usd;
    }
    let mut rows: Vec<Row> = ctx
        .gh
        .list()?
        .into_iter()
        .map(|issue| {
            let history = events.get(&issue.number).map_or(&[][..], Vec::as_slice);
            let (standing, status) = standing(ctx, &issue, history);
            let kind = Kind::ALL
                .into_iter()
                .map(Kind::label)
                .find(|k| issue.has(k));
            let cost = spent
                .get(&issue.number)
                .map_or(String::new(), |usd| format!("${usd:.2}"));
            Row {
                standing,
                number: issue.number,
                cells: [
                    issue.number.to_string(),
                    kind.unwrap_or_default().to_string(),
                    issue.phase().map_or("", Phase::name).to_string(),
                    issue.title,
                    cost,
                ],
                status,
            }
        })
        .collect();
    rows.sort_by(|a, b| (&a.standing, a.number).cmp(&(&b.standing, b.number)));
    out::row(&HEADER.map(String::from), &WIDTHS, "", false);
    for row in &rows {
        out::row(
            &row.cells,
            &WIDTHS,
            &row.status,
            row.standing == Standing::NeedsYou,
        );
    }
    Ok(())
}

fn events_by_issue(ctx: &Ctx) -> Result<HashMap<u64, Vec<Event>>> {
    let mut events: HashMap<u64, Vec<Event>> = HashMap::new();
    for record in ctx.log.records()? {
        events.entry(record.issue).or_default().push(record.event);
    }
    Ok(events)
}

pub fn untriaged(ctx: &Ctx) -> Result<Vec<u64>> {
    let events = events_by_issue(ctx)?;
    let mut numbers: Vec<u64> = ctx
        .gh
        .list()?
        .iter()
        .filter(|issue| {
            let history = events.get(&issue.number).map_or(&[][..], Vec::as_slice);
            waiting_for_triage(issue, history)
        })
        .map(|issue| issue.number)
        .collect();
    numbers.sort_unstable();
    Ok(numbers)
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

fn standing(ctx: &Ctx, issue: &Issue, events: &[Event]) -> (Standing, String) {
    let n = issue.number;
    if issue.has(NEEDS_YOU) {
        let command = if issue.phase() == Some(Phase::ReadyToMerge) {
            "fx merge"
        } else {
            "fx build"
        };
        return (Standing::NeedsYou, format!("needs you · {command} {n}"));
    }
    if log::live(events) {
        let status = if issue.phase() == Some(Phase::Failed) {
            format!("failed · fx drop {n}")
        } else if ctx.project.driven(n) {
            "running".into()
        } else {
            format!("stopped · fx build {n}")
        };
        return (Standing::InFlight, status);
    }
    if issue.phase() == Some(Phase::Queued) {
        return (Standing::Queued, format!("fx shape {n}"));
    }
    let status = match verdict_basis(events) {
        None if triaged_on_github(issue) => String::new(),
        None => format!("not triaged · fx triage {n}"),
        Some(basis) if *basis != triage::basis(issue) => format!("stale · fx triage {n}"),
        Some(_) => String::new(),
    };
    (Standing::Rest, status)
}
