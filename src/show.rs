use crate::issues::{self, Record};
use crate::{Ctx, out};
use anyhow::{Result, bail};
use serde::Serialize;

const MISSING: &str = "Could not resolve to an Issue";

#[derive(Serialize)]
struct Detail<'a> {
    #[serde(flatten)]
    record: Record,
    body: &'a str,
    comments: Vec<CommentOut<'a>>,
}

#[derive(Serialize)]
struct CommentOut<'a> {
    author: &'a str,
    created_at: &'a str,
    body: &'a str,
}

pub fn show(ctx: &Ctx, number: u64, json: bool) -> Result<()> {
    let issue = match ctx.gh.view(number) {
        Ok(issue) => issue,
        Err(e) if format!("{e:#}").contains(MISSING) => {
            bail!("#{number} does not exist on GitHub; check the number")
        }
        Err(e) => return Err(e),
    };
    if json {
        let events = ctx.log.events(number)?;
        let cost = issues::spent_by_issue(ctx)?
            .remove(&number)
            .unwrap_or_default();
        let (record, ..) = Record::new(ctx, &issue, &events, cost);
        return out::json(&Detail {
            record,
            body: &issue.body,
            comments: issue
                .comments
                .iter()
                .map(|c| CommentOut {
                    author: &c.author.login,
                    created_at: &c.created_at,
                    body: &c.body,
                })
                .collect(),
        });
    }
    out::heading(&format!("#{} {}", issue.number, issue.title));
    out::line(&format!(
        "{}, opened by {} on {}",
        out::state(issue.closed_at.is_none()),
        issue.author.login,
        day(&issue.created_at)
    ));
    if !issue.labels.is_empty() {
        let names: Vec<&str> = issue.labels.iter().map(|l| l.name.as_str()).collect();
        out::line(&format!("labels: {}", names.join(", ")));
    }
    out::line(&issue.url);
    if !issue.body.trim().is_empty() {
        out::line("");
        out::line(issue.body.trim());
    }
    for comment in &issue.comments {
        out::line("");
        out::heading(&format!(
            "{} · {}",
            comment.author.login,
            day(&comment.created_at)
        ));
        out::line(comment.body.trim());
    }
    Ok(())
}

fn day(timestamp: &str) -> &str {
    timestamp.split_once('T').map_or(timestamp, |(day, _)| day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timestamp_shows_its_day() {
        assert_eq!(day("2026-10-20T09:00:00Z"), "2026-10-20");
        assert_eq!(day(""), "");
    }
}
