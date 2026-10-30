use crate::Ctx;
use crate::log::Event;
use crate::out;
use crate::report::{SubIssue, Triage};
use anyhow::{Result, bail};

pub fn offer(ctx: &Ctx, issue: u64, count: usize) -> Result<()> {
    if out::choose(&format!("File {count} sub-issues?"), &["no", "yes"]) == Some('y') {
        file(ctx, issue)?;
    }
    Ok(())
}

// Files the sub-issues of the issue's latest split that are not filed yet.
pub fn file(ctx: &Ctx, issue: u64) -> Result<()> {
    let events = ctx.log.events(issue)?;
    let Some(at) = events.iter().rposition(is_split) else {
        bail!("#{issue} has no split; run `fx triage {issue}` to see whether it needs one");
    };
    let superseded = events[at..]
        .iter()
        .any(|e| matches!(e, Event::Triaged { verdict, .. } if verdict.state != Triage::Split));
    if superseded {
        bail!(
            "#{issue}'s split was superseded by a later triage; run `fx triage {issue}` to see whether it needs one"
        );
    }
    let sub_issues = match &events[at] {
        Event::Triaged { verdict, .. } => &verdict.sub_issues,
        Event::Split { sub_issues } => sub_issues,
        _ => unreachable!("is_split matched"),
    };
    let todo: Vec<&SubIssue> = sub_issues
        .iter()
        .filter(|s| {
            !events[at..]
                .iter()
                .any(|e| matches!(e, Event::SubFiled { title, .. } if *title == s.title))
        })
        .collect();
    if todo.is_empty() {
        out::step(&format!("#{issue}'s sub-issues are already filed"));
        return Ok(());
    }
    for sub in &todo {
        let body = format!("{}\n\nSplit from #{issue}", sub.covers);
        let number = ctx.gh.create_issue(&sub.title, &body)?;
        ctx.log.append(
            issue,
            Event::SubFiled {
                title: sub.title.clone(),
                number,
            },
        )?;
        if let Err(e) = ctx.gh.link_sub_issue(issue, number) {
            out::failed(&format!(
                "#{number} is filed but not linked to #{issue}, which has it only as \"Split from #{issue}\": {e:#}"
            ));
        }
        out::step(&format!("filed #{number} {}", sub.title));
    }
    out::done(&format!("filed {} sub-issues of #{issue}", todo.len()));
    Ok(())
}

fn is_split(event: &Event) -> bool {
    matches!(event, Event::Split { .. })
        || matches!(event, Event::Triaged { verdict, .. } if verdict.state == Triage::Split)
}
