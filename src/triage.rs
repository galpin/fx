use crate::bot::{self, Ended, Job, Report};
use crate::gh::{Issue, Phase};
use crate::log::{self, Event};
use crate::report::{Kind, Outcome, Question, Role, Stage, Triage, Verdict};
use crate::{Ctx, out};
use anyhow::{Result, bail};

// Ends every comment factory writes, so a verdict's basis can leave them out.
pub const SIGNED: &str = "<!-- fx -->";
pub const MARKER: &str = "<!-- fx:issue v1 ";
const ORIGINAL: &str = "<details><summary>Original issue</summary>";
const BRIEF: &str = include_str!("../briefs/triager.md");

// What a verdict stands on: the body and what people said. factory's own comments don't count.
pub fn basis(issue: &Issue) -> String {
    let said: String = issue
        .comments
        .iter()
        .filter(|c| !c.body.trim_end().ends_with(SIGNED))
        .map(|c| {
            format!(
                "\n\n@{}: {}",
                c.author.login,
                c.body.replace("\r\n", "\n").trim()
            )
        })
        .collect();
    format!("{}{said}", issue.body.replace("\r\n", "\n").trim())
}

impl Report for Verdict {
    fn check(&self) -> Result<(), String> {
        let rewrites = matches!(self.state, Triage::Ready | Triage::NeedsInfo);
        match &self.body {
            None if rewrites => return Err("`body` is required for ready and needs_info".into()),
            Some(body) if rewrites && !body.trim_start().starts_with(MARKER) => {
                return Err(format!("`body` must start with `{MARKER}<kind> -->`"));
            }
            Some(_) if !rewrites => {
                return Err("`body` must be null unless ready or needs_info".into());
            }
            _ => {}
        }
        if self.state == Triage::NeedsInfo && self.questions.is_empty() {
            return Err("needs_info needs at least one question".into());
        }
        if self.state == Triage::Split && self.sub_issues.len() < 2 {
            return Err("split needs at least two sub_issues".into());
        }
        for q in &self.questions {
            if let Some(r) = &q.recommended
                && !q.options.contains(r)
            {
                return Err(format!("recommended `{r}` is not one of its options"));
            }
        }
        Ok(())
    }

    fn ended(&self) -> Ended {
        Ended::plain(Outcome::Done, self.summary.clone())
    }
}

pub fn triage(ctx: &Ctx, number: u64) -> Result<Verdict> {
    if log::live(&ctx.log.events(number)?) {
        bail!("#{number} has a change in progress; run `fx build {number}` to continue it");
    }
    let mut issue = ctx.gh.view(number)?;
    out::step(&format!("triaging #{number} {}", issue.title));
    let brief = bot::render(
        BRIEF,
        &[
            ("repo", &ctx.project.repo),
            ("number", &number.to_string()),
            ("skills", &bot::skill_list(ctx, Role::Triager)?),
            ("issue", &issue_text(&issue)),
        ],
    );
    let job = Job {
        issue: number,
        role: Role::Triager,
        stage: Stage::Triage,
        tier: bot::tier(ctx, Role::Triager),
        cwd: &ctx.project.root,
        brief,
        read_only: true,
    };
    let verdict = bot::run::<Verdict>(ctx, job)?.map_err(anyhow::Error::msg)?;
    if let Some(body) = &verdict.body {
        issue.body = canonical(body, &issue.body);
        ctx.gh.edit_body(number, &issue.body)?;
    }
    let (phase, closing) = match verdict.state {
        Triage::Ready => (Some(Phase::Ready), None),
        Triage::NeedsInfo => (Some(Phase::NeedsInfo), None),
        Triage::Split => (Some(Phase::Split), None),
        Triage::NotPlanned if verdict.duplicate_of.is_some() => (None, Some("duplicate")),
        Triage::NotPlanned => (None, Some("wontfix")),
    };
    let mut add = vec![verdict.kind.label()];
    add.extend(closing);
    let stale: Vec<&str> = Kind::ALL
        .map(Kind::label)
        .into_iter()
        .filter(|k| *k != verdict.kind.label())
        .collect();
    ctx.gh.label(issue.number, phase, false, &add, &stale)?;
    ctx.gh.comment(number, &comment(&verdict))?;
    ctx.log.append(
        number,
        Event::Triaged {
            verdict: verdict.clone(),
            basis: basis(&issue),
        },
    )?;
    let said = format!("#{number} {}: {}", headline(&verdict), verdict.summary);
    if verdict.state == Triage::Ready {
        out::done(&said);
    } else {
        out::waiting(&said);
    }
    out::detail(link(&issue));
    Ok(verdict)
}

fn link(issue: &Issue) -> &str {
    &issue.url
}

pub fn issue_text(issue: &Issue) -> String {
    let comments: String = issue
        .comments
        .iter()
        .map(|c| format!("\n--- @{} commented:\n{}\n", c.author.login, c.body.trim()))
        .collect();
    format!(
        "#{}: {}\n\n{}\n{comments}",
        issue.number,
        issue.title,
        issue.body.trim()
    )
}

// The rewritten body, then the reporter's original, collapsed. A body that already holds its
// original keeps it as it was.
fn canonical(rewritten: &str, current: &str) -> String {
    let original = match current.find(ORIGINAL) {
        Some(at) => current[at..].trim_end().to_string(),
        None => format!("{ORIGINAL}\n\n{}\n\n</details>", current.trim()),
    };
    format!("{}\n\n{original}\n", rewritten.trim())
}

fn headline(verdict: &Verdict) -> &'static str {
    match verdict.state {
        Triage::Ready => "is ready to shape",
        Triage::NeedsInfo => "needs information",
        Triage::Split => "should be split",
        Triage::NotPlanned => "is not planned",
    }
}

fn comment(verdict: &Verdict) -> String {
    let mut lines = vec![
        format!(
            "**This issue {}.** Kind: {}",
            headline(verdict),
            verdict.kind.label()
        ),
        String::new(),
        verdict.summary.clone(),
    ];
    if !verdict.questions.is_empty() {
        lines.extend(["".into(), "**Questions**".into()]);
        for (i, q) in verdict.questions.iter().enumerate() {
            lines.push(format!("{}. {}", i + 1, q.question));
            lines.extend(options(q));
        }
    }
    if !verdict.sub_issues.is_empty() {
        lines.extend(["".into(), "**Proposed sub-issues**".into()]);
        for s in &verdict.sub_issues {
            lines.push(format!("- **{}**: {}", s.title, s.covers));
        }
    }
    if let Some(original) = verdict.duplicate_of {
        lines.extend(["".into(), format!("Duplicate of #{original}.")]);
    }
    lines.extend(["".into(), format!("<sub>factory</sub> {SIGNED}")]);
    lines.join("\n")
}

fn options(q: &Question) -> Vec<String> {
    q.options
        .iter()
        .map(|o| {
            if q.recommended.as_ref() == Some(o) {
                format!("   - {o} (recommended)")
            } else {
                format!("   - {o}")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_original_once() {
        let first = canonical(
            "<!-- fx:issue v1 bug -->\n## Summary\nTwice.",
            "it sends twice",
        );
        assert!(first.ends_with(
            "<details><summary>Original issue</summary>\n\nit sends twice\n\n</details>\n"
        ));
        let again = canonical(
            "<!-- fx:issue v1 bug -->\n## Summary\nTwice, on retry.",
            &first,
        );
        assert_eq!(again.matches(ORIGINAL).count(), 1);
        assert!(again.contains("it sends twice") && again.contains("on retry"));
    }

    #[test]
    fn the_link_is_the_url_github_reports() {
        let issue: Issue = serde_json::from_str(
            r#"{"number": 9, "title": "t", "url": "https://ghe.example.com/acme/app/issues/9"}"#,
        )
        .unwrap();
        assert_eq!(link(&issue), "https://ghe.example.com/acme/app/issues/9");
    }

    #[test]
    fn a_verdict_needs_a_body_in_the_format_when_it_rewrites() {
        let verdict = |state, body: Option<&str>| Verdict {
            state,
            kind: crate::report::Kind::Bug,
            summary: "s".into(),
            questions: Vec::new(),
            notes: String::new(),
            body: body.map(String::from),
            sub_issues: Vec::new(),
            duplicate_of: None,
        };
        assert!(verdict(Triage::Ready, None).check().is_err());
        assert!(verdict(Triage::Ready, Some("## Summary")).check().is_err());
        let formatted = "<!-- fx:issue v1 bug -->\n## Summary";
        assert!(verdict(Triage::Ready, Some(formatted)).check().is_ok());
        assert!(verdict(Triage::NotPlanned, None).check().is_ok());
    }
}
