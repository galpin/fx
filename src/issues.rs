use crate::gh::{Issue, NEEDS_YOU};
use crate::log::{self, Event, Kind};
use crate::{Ctx, out, triage};
use anyhow::Result;

const KINDS: [Kind; 6] = [
    Kind::Bug,
    Kind::Feature,
    Kind::Performance,
    Kind::Docs,
    Kind::Chore,
    Kind::Question,
];

pub fn list(ctx: &Ctx) -> Result<()> {
    let records = ctx.log.records()?;
    let costs = ctx.log.costs()?;
    let mut rows: Vec<(u8, u64, Vec<String>, String, bool)> = Vec::new();
    for issue in ctx.gh.list()? {
        let events: Vec<Event> = records
            .iter()
            .filter(|r| r.issue == issue.number)
            .map(|r| r.event.clone())
            .collect();
        let (order, status) = status(ctx, &issue, &events);
        let usd: f64 = costs
            .iter()
            .filter(|c| c.issue == issue.number)
            .map(|c| c.usd)
            .sum();
        let kind = KINDS
            .iter()
            .map(|k| k.label())
            .find(|k| issue.has(k))
            .unwrap_or("");
        let cost = if usd > 0.0 {
            format!("${usd:.2}")
        } else {
            String::new()
        };
        let cells = vec![
            issue.number.to_string(),
            kind.to_string(),
            issue.stage().unwrap_or("").to_string(),
            issue.title.clone(),
            cost,
        ];
        rows.push((order, issue.number, cells, status, order == 0));
    }
    rows.sort_by_key(|r| (r.0, r.1));
    let widths = [5, 12, 15, 40, 7];
    let header = ["#", "KIND", "STAGE", "TITLE", "COST"];
    out::row(
        &header
            .iter()
            .zip(widths)
            .map(|(h, w)| (*h, w))
            .collect::<Vec<_>>(),
        "",
        false,
    );
    for (_, _, cells, status, waiting) in &rows {
        let cells: Vec<(&str, usize)> = cells.iter().map(String::as_str).zip(widths).collect();
        out::row(&cells, status, *waiting);
    }
    Ok(())
}

// Where the issue sorts, and what to say about it: needs you, in flight, queued, then the rest.
fn status(ctx: &Ctx, issue: &Issue, events: &[Event]) -> (u8, String) {
    let n = issue.number;
    if issue.has(NEEDS_YOU) {
        let command = if issue.stage() == Some("ready to merge") {
            "fx merge"
        } else {
            "fx build"
        };
        return (0, format!("needs you · {command} {n}"));
    }
    if log::live(events) {
        if issue.stage() == Some("failed") {
            return (1, format!("failed · fx drop {n}"));
        }
        if !ctx.project.driven(n) {
            return (1, format!("stopped · fx build {n}"));
        }
        return (1, "running".into());
    }
    if issue.stage() == Some("queued") {
        return (2, format!("fx shape {n}"));
    }
    let triaged = events.iter().rev().find_map(|e| match e {
        Event::Triaged { basis, .. } => Some(basis),
        _ => None,
    });
    match triaged {
        None => (3, format!("not triaged · fx triage {n}")),
        Some(basis) if *basis != triage::basis(issue) => (3, format!("stale · fx triage {n}")),
        Some(_) => (3, String::new()),
    }
}
