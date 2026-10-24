use crate::{Ctx, out};
use anyhow::Result;
use serde::Serialize;

const HEADER: [&str; 9] = [
    "#", "ATTEMPT", "STAGE", "ROLE", "MODEL", "TIER", "COST", "SECS", "OUTCOME",
];
const WIDTHS: [usize; 9] = [6, 8, 9, 9, 24, 8, 8, 6, 12];

pub fn show(ctx: &Ctx) -> Result<()> {
    let mut costs = ctx.log.costs()?;
    if costs.is_empty() {
        out::step("No costs recorded");
        return Ok(());
    }
    costs.sort_by_key(|cost| cost.at);
    out::row(&HEADER.map(String::from), &WIDTHS, "", false);
    let mut total = 0.0;
    for cost in &costs {
        total += cost.usd;
        let cells = [
            cost.issue.to_string(),
            cost.attempt.to_string(),
            name(&cost.stage),
            name(&cost.role),
            cost.model.clone(),
            cost.tier.name().to_string(),
            format!("${:.2}", cost.usd),
            cost.secs.to_string(),
            name(&cost.outcome),
        ];
        out::row(&cells, &WIDTHS, "", false);
    }
    let total = [
        "total".to_string(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        format!("${total:.2}"),
        String::new(),
        String::new(),
    ];
    out::row(&total, &WIDTHS, "", false);
    Ok(())
}

fn name(value: &impl Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}
