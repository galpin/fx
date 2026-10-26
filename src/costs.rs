use crate::log::Cost;
use crate::{Ctx, out};
use anyhow::Result;
use serde::Serialize;
use std::collections::BTreeMap;

const HEADER: [&str; 9] = [
    "#", "ATTEMPT", "STAGE", "ROLE", "MODEL", "TIER", "COST", "SECS", "OUTCOME",
];

pub fn show(ctx: &Ctx) -> Result<()> {
    let mut costs = ctx.log.costs()?;
    if costs.is_empty() {
        out::step("No costs recorded");
        return Ok(());
    }
    costs.sort_by_key(|cost| cost.at);
    let widths = widths(&costs);
    out::row(&HEADER.map(String::from), &widths, "", false);
    let mut by_issue: BTreeMap<u64, Vec<&Cost>> = BTreeMap::new();
    for cost in &costs {
        by_issue.entry(cost.issue).or_default().push(cost);
    }
    for (issue, attempts) in &by_issue {
        for cost in attempts {
            out::row(&attempt(cost), &widths, "", false);
        }
        let usd: f64 = attempts.iter().map(|cost| cost.usd).sum();
        out::total(&total_row(&issue.to_string(), "total", usd), &widths);
    }
    let usd: f64 = costs.iter().map(|cost| cost.usd).sum();
    out::total(&total_row("total", "", usd), &widths);
    Ok(())
}

fn widths(costs: &[Cost]) -> [usize; 9] {
    let model = costs
        .iter()
        .map(|cost| cost.model.chars().count())
        .fold(HEADER[4].len(), usize::max);
    [6, 8, 9, 9, model, 8, 8, 6, 12]
}

fn attempt(cost: &Cost) -> [String; 9] {
    [
        cost.issue.to_string(),
        cost.attempt.to_string(),
        name(&cost.stage),
        name(&cost.role),
        cost.model.clone(),
        cost.tier.name().to_string(),
        format!("${:.2}", cost.usd),
        cost.secs.to_string(),
        name(&cost.outcome),
    ]
}

fn total_row(first: &str, second: &str, usd: f64) -> [String; 9] {
    let cost = format!("${usd:.2}");
    [first, second, "", "", "", "", &cost, "", ""].map(String::from)
}

pub fn name(value: &impl Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}
