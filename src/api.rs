use crate::gh::Phase;
use crate::{Ctx, issues, log};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use tiny_http::Method;

pub fn handle(ctx: &Ctx, method: &Method, path: &str) -> Result<Option<Value>> {
    let parts: Vec<&str> = path.trim_start_matches("/api/").split('/').collect();
    let value = match (method, parts.as_slice()) {
        (Method::Get, ["issues"]) => list(ctx)?,
        (Method::Post, ["issues", n, "queue"]) => {
            let n: u64 = n.parse()?;
            if log::live(&ctx.log.events(n)?) {
                bail!("#{n} already has a change; `fx go {n}` continues it");
            }
            ctx.gh.label(n, Some(Phase::Queued), false, &[], &[])?;
            json!({})
        }
        (Method::Delete, ["issues", n, "queue"]) => {
            let n: u64 = n.parse()?;
            if log::live(&ctx.log.events(n)?) {
                bail!("#{n} has a live change; drop it with `fx drop {n}`");
            }
            if ctx.gh.view(n)?.phase() != Some(Phase::Queued) {
                bail!("#{n} is not queued");
            }
            ctx.gh.label(n, None, false, &[], &[])?;
            json!({})
        }
        _ => return Ok(None),
    };
    Ok(Some(value))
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
        row["driven"] = json!(ctx.project.driven(issue.number));
        rows.push((standing, row));
    }
    rows.sort_by_key(|(standing, row)| (*standing, row["number"].as_u64()));
    let issues: Vec<Value> = rows.into_iter().map(|(_, row)| row).collect();
    Ok(json!({ "repo": ctx.project.repo, "issues": issues }))
}
