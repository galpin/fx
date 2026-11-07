use crate::bot::{self, Ended, Job, Report};
use crate::gh::{self, Issue, Phase};
use crate::log::{self, Decision, Event};
use crate::report::{self, Human, Kind, Outcome, Question, Role, Spec, Stage, Triage, Verdict};
use crate::{Ctx, out, parent, roles};
use anyhow::{Result, bail};
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

// Ends every comment factory writes, so a verdict's basis can leave them out.
pub const SIGNED: &str = "<!-- fx -->";
pub const MARKER: &str = "<!-- fx:issue v1 ";
pub(crate) const ORIGINAL: &str = "<details><summary>Original issue</summary>";
const TITLE: &str = "**Title:** ";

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
        if let Some(title) = &self.title {
            if !rewrites {
                return Err("`title` must be null unless ready or needs_info".into());
            }
            if title.trim().is_empty() {
                return Err("`title` must not be blank".into());
            }
        }
        if rewrites {
            report::decided(self.spec, &self.spec_reason, self.human, &self.human_reason)?;
        }
        if self.state == Triage::NeedsInfo && self.questions.is_empty() {
            return Err("needs_info needs at least one question".into());
        }
        if self.state == Triage::Explore && self.reason.trim().is_empty() {
            return Err("explore needs a `reason`".into());
        }
        if self.state != Triage::Explore && !self.reason.is_empty() {
            return Err("`reason` must be empty unless the state is explore".into());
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
        bail!("#{number} has a change in progress; run `fx go {number}` to continue it");
    }
    let mut issue = ctx.gh.view(number)?;
    if issue.phase() == Some(Phase::Parent) {
        return Err(parent::refusal(number, &[]));
    }
    out::step(&format!("triaging #{number} {}", issue.title));
    let prompt = bot::render(
        &roles::get(Role::Triager).prompt,
        &[
            ("repo", &ctx.project.repo),
            ("number", &number.to_string()),
            ("skills", &bot::skill_list(ctx, Role::Triager)?),
            ("issue", &issue_text_with_images(ctx, &issue)),
        ],
    );
    let job = Job {
        issue: number,
        role: Role::Triager,
        stage: Stage::Triage,
        tier: bot::tier(ctx, Role::Triager),
        cwd: &ctx.project.root,
        prompt,
        commit: None,
    };
    let verdict = bot::run::<Verdict>(ctx, job)?.map_err(anyhow::Error::msg)?;
    let new_title = retitle(&verdict, &issue.title);
    if let Some(body) = &verdict.body {
        issue.body = canonical(body, &issue.body, new_title.map(|_| issue.title.as_str()));
        ctx.gh.edit_body(number, &issue.body)?;
    }
    if let Some(title) = new_title {
        ctx.gh.edit_title(number, title)?;
    }
    let (phase, closing) = match verdict.state {
        Triage::Ready => (Some(Phase::Ready), None),
        Triage::NeedsInfo => (Some(Phase::NeedsInfo), None),
        Triage::Explore => (Some(Phase::Parent), None),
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
    ctx.gh.comment(
        number,
        &match verdict.state {
            Triage::Explore => explore_comment(&verdict.reason),
            _ => comment(&verdict),
        },
    )?;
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

pub fn settle(ctx: &Ctx, number: u64) -> Result<Verdict> {
    let mut verdict = triage(ctx, number)?;
    while !out::unattended() && verdict.state == Triage::NeedsInfo {
        let Some(answers) = answer_questions(&verdict.questions) else {
            break;
        };
        ctx.gh.comment(number, &answers)?;
        verdict = triage(ctx, number)?;
    }
    Ok(verdict)
}

// One answer per question; None as soon as the person chooses later.
fn answer_questions(questions: &[Question]) -> Option<String> {
    let answers = questions
        .iter()
        .map(|q| {
            if q.options.is_empty() {
                Some(out::ask(&format!("{} (blank for later)", q.question))?)
                    .filter(|a| !a.is_empty())
            } else {
                let at = out::pick(&q.question, &q.options, q.recommended.as_deref())?;
                Some(q.options[at].clone())
            }
        })
        .collect::<Option<Vec<_>>>()?;
    Some(answers_comment(questions, &answers))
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

const IMAGE_HOSTS: [&str; 2] = [
    "https://github.com/user-attachments/",
    "https://user-images.githubusercontent.com/",
];
const IMAGE_OPENERS: [(&str, char); 2] = [("](", ')'), ("src=\"", '"')];

// The issue as a bot reads it, with each image it links saved under the project's `images`
// directory and the link replaced by that file's path.
pub fn issue_text_with_images(ctx: &Ctx, issue: &Issue) -> String {
    let dir = ctx
        .project
        .dir()
        .join("images")
        .join(issue.number.to_string());
    link_images(&issue_text(issue), |url| {
        let mut hasher = DefaultHasher::new();
        url.hash(&mut hasher);
        let name = format!("{:016x}", hasher.finish());
        let saved = gh::IMAGE_EXTENSIONS
            .iter()
            .map(|extension| dir.join(&name).with_extension(extension))
            .find(|path| path.exists());
        match saved {
            Some(path) => Ok(path),
            None => {
                fs::create_dir_all(&dir)?;
                gh::download_image(url, &dir, &name)
            }
        }
    })
}

// A link `fetch` fails on stays, followed by why the image could not be read.
fn link_images(text: &str, mut fetch: impl FnMut(&str) -> Result<PathBuf>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((at, opener, end)) = IMAGE_OPENERS
        .iter()
        .flat_map(|&(opener, end)| IMAGE_HOSTS.map(|host| (format!("{opener}{host}"), opener, end)))
        .filter_map(|(start, opener, end)| Some((rest.find(&start)?, opener, end)))
        .min_by_key(|(at, ..)| *at)
    {
        let start = at + opener.len();
        let len = rest[start..]
            .find(|c: char| c == end || c.is_whitespace())
            .unwrap_or(rest.len() - start);
        let url = &rest[start..start + len];
        out.push_str(&rest[..start]);
        match fetch(url) {
            Ok(path) => out.push_str(&path.display().to_string()),
            Err(err) => out.push_str(&format!("{url} (image could not be read: {err})")),
        }
        rest = &rest[start + len..];
    }
    out + rest
}

// The title to set, when the verdict asks for one that differs from the issue's.
fn retitle<'a>(verdict: &'a Verdict, current: &str) -> Option<&'a str> {
    verdict
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| *t != current)
}

// The rewritten body, then the reporter's original, collapsed. A body that already holds its
// original keeps it as it was. The reporter's title is recorded there once, when triage replaces it.
pub(crate) fn canonical(rewritten: &str, current: &str, replaced: Option<&str>) -> String {
    let original = match current.find(ORIGINAL) {
        Some(at) => {
            let section = current[at..].trim_end();
            let rest = &section[ORIGINAL.len()..];
            match replaced {
                Some(title) if !rest.trim_start().starts_with(TITLE) => {
                    format!("{ORIGINAL}\n\n{TITLE}{title}{rest}")
                }
                _ => section.to_string(),
            }
        }
        // A body fx wrote with nothing of the reporter's in it, such as a parent made from an idea.
        None if replaced.is_none()
            && (current.trim().is_empty() || current.trim_start().starts_with(MARKER)) =>
        {
            return format!("{}\n", rewritten.trim());
        }
        None => {
            let title = replaced
                .map(|t| format!("{TITLE}{t}\n\n"))
                .unwrap_or_default();
            format!("{ORIGINAL}\n\n{title}{}\n\n</details>", current.trim())
        }
    };
    format!("{}\n\n{original}\n", rewritten.trim())
}

fn headline(verdict: &Verdict) -> &'static str {
    match verdict.state {
        Triage::Ready => "is ready to propose",
        Triage::NeedsInfo => "needs information",
        Triage::Explore => "is too big for one change",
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
    if let Some(original) = verdict.duplicate_of {
        lines.extend(["".into(), format!("Duplicate of #{original}.")]);
    }
    if let (Some(spec), Some(human)) = (verdict.spec, verdict.human) {
        lines.push(String::new());
        lines.extend(decision_lines(
            (spec, &verdict.spec_reason),
            (human, &verdict.human_reason),
        ));
    }
    lines.extend(["".into(), format!("<sub>factory</sub> {SIGNED}")]);
    lines.join("\n")
}

fn decision_lines(
    (spec, spec_reason): (Spec, &str),
    (human, human_reason): (Human, &str),
) -> [String; 2] {
    [
        format!("spec: {} ({})", spec.name(), spec_reason.trim()),
        format!("human: {} ({})", human.name(), human_reason.trim()),
    ]
}

pub fn judged_comment(decision: &Decision) -> String {
    let mut lines = vec!["**Review needed**".to_string(), String::new()];
    lines.extend(decision_lines(
        (decision.spec, &decision.spec_reason),
        (decision.human, &decision.human_reason),
    ));
    if !decision.floors.is_empty() {
        lines.push(format!("floors: {}", decision.floors.join(", ")));
    }
    lines.extend(["".into(), format!("<sub>factory</sub> {SIGNED}")]);
    lines.join("\n")
}

pub fn explore_comment(reason: &str) -> String {
    format!(
        "**This issue is too big for one change.** {} Explore it in `fx ui` to break it down.\n\n<sub>factory</sub> {SIGNED}",
        reason.trim()
    )
}

pub fn answers_comment(questions: &[Question], answers: &[String]) -> String {
    let mut lines = vec!["**Answers**".to_string()];
    for (i, (q, answer)) in questions.iter().zip(answers).enumerate() {
        lines.extend([
            String::new(),
            format!("{}. {}", i + 1, q.question),
            format!("> {answer}"),
        ]);
    }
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
    use std::path::Path;

    fn saved(url: &str) -> Result<PathBuf> {
        Ok(Path::new("/images").join(url.rsplit('/').next().unwrap()))
    }

    #[test]
    fn a_markdown_image_becomes_its_local_path() {
        let text = "see ![shot](https://github.com/user-attachments/assets/abc) here";
        assert_eq!(link_images(text, saved), "see ![shot](/images/abc) here");
    }

    #[test]
    fn an_img_tag_becomes_its_local_path() {
        let text = r#"<img width="1" src="https://user-images.githubusercontent.com/1/a.png" />"#;
        assert_eq!(
            link_images(text, saved),
            r#"<img width="1" src="/images/a.png" />"#
        );
    }

    #[test]
    fn other_links_are_left_alone() {
        let text = "![x](https://example.com/a.png) and https://github.com/user-attachments/files/1/log.txt";
        assert_eq!(link_images(text, |_| panic!("fetched")), text);
    }

    #[test]
    fn an_image_that_cannot_be_fetched_keeps_its_link_and_says_why() {
        let text = "![a](https://github.com/user-attachments/assets/1) ![b](https://github.com/user-attachments/assets/2)";
        let out = link_images(text, |url| {
            if url.ends_with('1') {
                bail!("HTTP 404")
            }
            saved(url)
        });
        assert_eq!(
            out,
            "![a](https://github.com/user-attachments/assets/1 (image could not be read: HTTP 404)) ![b](/images/2)"
        );
    }

    #[test]
    fn the_answers_comment_pairs_each_question_with_its_answer() {
        let ask = |question: &str| Question {
            question: question.into(),
            options: Vec::new(),
            recommended: None,
        };
        let comment = answers_comment(
            &[ask("Which store?"), ask("Keep old data?")],
            &["SQLite".into(), "yes".into()],
        );
        assert_eq!(
            comment,
            "**Answers**\n\n1. Which store?\n> SQLite\n\n2. Keep old data?\n> yes"
        );
    }

    #[test]
    fn keeps_the_original_once() {
        let first = canonical(
            "<!-- fx:issue v1 bug -->\n## Summary\nTwice.",
            "it sends twice",
            None,
        );
        assert!(first.ends_with(
            "<details><summary>Original issue</summary>\n\nit sends twice\n\n</details>\n"
        ));
        let again = canonical(
            "<!-- fx:issue v1 bug -->\n## Summary\nTwice, on retry.",
            &first,
            None,
        );
        assert_eq!(again.matches(ORIGINAL).count(), 1);
        assert!(again.contains("it sends twice") && again.contains("on retry"));
    }

    #[test]
    fn a_retitle_records_the_reporters_title_in_the_original() {
        let first = canonical(
            "<!-- fx:issue v1 bug -->\n## Summary\nTwice.",
            "it sends twice",
            Some("it breaks"),
        );
        assert!(first.ends_with(
            "<details><summary>Original issue</summary>\n\n**Title:** it breaks\n\nit sends twice\n\n</details>\n"
        ));
    }

    #[test]
    fn a_retitle_adds_the_title_line_to_an_existing_original_once() {
        let earlier = canonical(
            "<!-- fx:issue v1 bug -->\n## Summary",
            "it sends twice",
            None,
        );
        let retitled = canonical(
            "<!-- fx:issue v1 bug -->\n## Summary",
            &earlier,
            Some("it breaks"),
        );
        assert_eq!(retitled.matches("**Title:**").count(), 1);
        assert!(retitled.contains("**Title:** it breaks\n\nit sends twice"));
    }

    #[test]
    fn a_second_retitle_keeps_the_first_title() {
        let first = canonical(
            "<!-- fx:issue v1 bug -->\n## Summary",
            "it sends twice",
            Some("it breaks"),
        );
        let second = canonical(
            "<!-- fx:issue v1 bug -->\n## Summary",
            &first,
            Some("Retry sends twice"),
        );
        assert_eq!(second.matches("**Title:**").count(), 1);
        assert!(second.contains("**Title:** it breaks"));
    }

    #[test]
    fn a_title_is_written_only_when_the_verdict_changes_it() {
        let verdict = |title: Option<&str>| Verdict {
            title: title.map(String::from),
            ..blank_verdict(Triage::Ready)
        };
        assert_eq!(retitle(&verdict(None), "it breaks"), None);
        assert_eq!(retitle(&verdict(Some("it breaks")), "it breaks"), None);
        assert_eq!(
            retitle(&verdict(Some(" Retry sends twice ")), "it breaks"),
            Some("Retry sends twice")
        );
    }

    #[test]
    fn a_title_needs_a_rewrite_and_must_not_be_blank() {
        let formatted = "<!-- fx:issue v1 bug -->\n## Summary";
        let verdict = |state, body: Option<&str>, title: Option<&str>| Verdict {
            body: body.map(String::from),
            title: title.map(String::from),
            ..blank_verdict(state)
        };
        assert!(
            verdict(Triage::Ready, Some(formatted), None)
                .check()
                .is_ok()
        );
        assert!(
            verdict(Triage::Ready, Some(formatted), Some("Retry sends twice"))
                .check()
                .is_ok()
        );
        assert!(
            verdict(Triage::Ready, Some(formatted), Some("  "))
                .check()
                .is_err()
        );
        assert!(
            verdict(Triage::NotPlanned, None, Some("Retry sends twice"))
                .check()
                .is_err()
        );
    }

    fn blank_verdict(state: Triage) -> Verdict {
        Verdict {
            state,
            kind: Kind::Bug,
            summary: "s".into(),
            questions: Vec::new(),
            notes: String::new(),
            body: None,
            reason: String::new(),
            duplicate_of: None,
            title: None,
            spec: Some(Spec::No),
            spec_reason: "copy only".into(),
            human: Some(Human::None),
            human_reason: "a few lines".into(),
        }
    }

    #[test]
    fn a_reason_goes_with_explore_and_nothing_else() {
        let mut explore = blank_verdict(Triage::Explore);
        assert!(explore.check().is_err());
        explore.reason = "Three asks.".into();
        assert!(explore.check().is_ok());
        let mut ready = blank_verdict(Triage::NotPlanned);
        ready.reason = "Three asks.".into();
        assert!(ready.check().is_err());
    }

    #[test]
    fn a_null_reason_is_a_missing_one() {
        let null_reason: Verdict =
            serde_json::from_str(r#"{"state":"explore","kind":"bug","summary":"s","reason":null}"#)
                .unwrap();
        assert!(null_reason.check().is_err());
        let not_planned: Verdict = serde_json::from_str(
            r#"{"state":"not_planned","kind":"bug","summary":"s","reason":null}"#,
        )
        .unwrap();
        assert!(not_planned.check().is_ok());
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
    fn a_ready_verdict_needs_a_reason_for_each_decision() {
        let formatted = "<!-- fx:issue v1 bug -->\n## Summary";
        let mut ready = Verdict {
            body: Some(formatted.into()),
            ..blank_verdict(Triage::Ready)
        };
        assert!(ready.check().is_ok());
        ready.human_reason = " ".into();
        assert!(ready.check().is_err());
        ready.human_reason = "tiny".into();
        ready.spec = None;
        assert!(ready.check().is_err());
        assert!(blank_verdict(Triage::NotPlanned).check().is_ok());
    }

    #[test]
    fn a_verdict_needs_a_body_in_the_format_when_it_rewrites() {
        let verdict = |state, body: Option<&str>| Verdict {
            body: body.map(String::from),
            ..blank_verdict(state)
        };
        assert!(verdict(Triage::Ready, None).check().is_err());
        assert!(verdict(Triage::Ready, Some("## Summary")).check().is_err());
        let formatted = "<!-- fx:issue v1 bug -->\n## Summary";
        assert!(verdict(Triage::Ready, Some(formatted)).check().is_ok());
        assert!(verdict(Triage::NotPlanned, None).check().is_ok());
    }
}
