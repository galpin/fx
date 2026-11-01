use crate::gh::{Issue, Phase};
use crate::log::Event;
use crate::triage::{self, MARKER, ORIGINAL};
use anyhow::{Result, anyhow, bail};
use std::fmt;

const KIND: &str = "explore";
const DASH: &str = " — ";

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Later {
    pub title: String,
    pub note: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Outline {
    pub outcome: String,
    pub decided: Vec<String>,
    pub later: Vec<Later>,
}

pub fn parse(body: &str) -> Result<Outline> {
    let body = body.replace("\r\n", "\n");
    let head = body.split(ORIGINAL).next().unwrap_or_default();
    let marker = format!("{MARKER}{KIND} -->");
    let Some(rest) = head.trim_start().strip_prefix(&marker) else {
        bail!("the body must start with `{marker}`");
    };
    let mut outline = Outline {
        outcome: String::new(),
        decided: Vec::new(),
        later: Vec::new(),
    };
    for section in rest.split("\n## ").map(|s| s.trim_start_matches("## ")) {
        let (name, text) = section.split_once('\n').unwrap_or((section, ""));
        let lines = || {
            text.lines()
                .filter_map(|l| l.trim().strip_prefix("- "))
                .map(|l| l.trim().to_string())
        };
        match name.trim() {
            "Outcome" => outline.outcome = text.trim().to_string(),
            "Decided" => outline.decided = lines().collect(),
            "Later" => {
                outline.later = lines()
                    .map(|l| match l.split_once(DASH) {
                        Some((title, note)) => Later {
                            title: title.trim().into(),
                            note: Some(note.trim().into()),
                        },
                        None => Later {
                            title: l,
                            note: None,
                        },
                    })
                    .collect();
            }
            _ => {}
        }
    }
    if outline.outcome.is_empty() {
        return Err(anyhow!("the body has no Outcome section"));
    }
    Ok(outline)
}

// `current` is the body as it stands; its Original issue section is kept as triage keeps it.
pub fn render(outline: &Outline, current: &str) -> String {
    let decided: String = outline.decided.iter().map(|d| format!("- {d}\n")).collect();
    let later: String = outline
        .later
        .iter()
        .map(|l| match &l.note {
            Some(note) => format!("- {}{DASH}{note}\n", l.title),
            None => format!("- {}\n", l.title),
        })
        .collect();
    let rewritten = format!(
        "{MARKER}{KIND} -->\n## Outcome\n{}\n\n## Decided\n{decided}\n## Later\n{later}",
        outline.outcome.trim()
    );
    triage::canonical(&rewritten, current, None)
}

#[derive(Debug, PartialEq, Eq, Default)]
pub struct Status {
    pub merged: usize,
    pub running: usize,
    pub queued: usize,
    pub waiting: usize,
    pub later: usize,
    pub exploring: bool,
}

impl Status {
    fn issues(&self) -> usize {
        self.merged + self.running + self.queued + self.waiting
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.exploring && self.issues() == 0 {
            return f.write_str("Exploring");
        }
        if self.issues() > 0 && self.merged == self.issues() && self.later == 0 {
            return f.write_str("All merged · close it");
        }
        let counts = [
            (
                self.issues(),
                if self.issues() == 1 {
                    "issue"
                } else {
                    "issues"
                },
            ),
            (self.merged, "merged"),
            (self.running, "running"),
            (self.queued, "queued"),
            (self.waiting, "waiting"),
            (self.later, "later"),
        ];
        let parts: Vec<String> = counts
            .iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, word)| format!("{n} {word}"))
            .collect();
        f.write_str(&parts.join(" · "))
    }
}

// None for a sub-issue closed without merging.
pub fn state(issue: &Issue, events: &[Event]) -> Option<&'static str> {
    let closed = issue.closed_at.is_some();
    if issue.has(Phase::Merged.label())
        || (closed && events.iter().any(|e| matches!(e, Event::Merged { .. })))
    {
        Some("merged")
    } else if closed {
        None
    } else if crate::log::live(events) {
        Some("running")
    } else if issue.has(Phase::Queued.label()) {
        Some("queued")
    } else {
        Some("waiting")
    }
}

// Each sub-issue comes with its change's events. One closed without merging is dropped from the
// counts. `exploring` is whether the chat is open.
pub fn status(subs: &[(Issue, Vec<Event>)], later: usize, exploring: bool) -> Status {
    let mut status = Status {
        later,
        exploring,
        ..Status::default()
    };
    for (issue, events) in subs {
        match state(issue, events) {
            Some("merged") => status.merged += 1,
            Some("running") => status.running += 1,
            Some("queued") => status.queued += 1,
            Some(_) => status.waiting += 1,
            None => {}
        }
    }
    status
}

pub fn open(subs: &[Issue]) -> Vec<u64> {
    subs.iter()
        .filter(|s| s.closed_at.is_none())
        .map(|s| s.number)
        .collect()
}

// Why fx leaves #`number` alone, and what to do instead.
pub fn refusal(number: u64, open: &[u64]) -> anyhow::Error {
    if open.is_empty() {
        return anyhow!("#{number} is a parent; explore it instead");
    }
    let list: Vec<String> = open.iter().map(u64::to_string).collect();
    anyhow!(
        "#{number} is a parent; queue its open sub-issues instead: `fx go {}`",
        list.join(" ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = "<!-- fx:issue v1 explore -->\n## Outcome\nParents work end to end.\n\n## Decided\n- Sub-issues are GitHub's\n- No stored status\n\n## Later\n- Explore a parent again — once the first three merge\n- Name the parent on running rows\n\n<details><summary>Original issue</summary>\n\nthe big idea\n\n</details>\n";

    fn issue(labels: &[&str], closed: bool) -> Issue {
        serde_json::from_value(serde_json::json!({
            "number": 1, "title": "t", "url": "u",
            "labels": labels.iter().map(|l| serde_json::json!({ "name": l })).collect::<Vec<_>>(),
            "closedAt": closed.then_some("2026-10-20T09:00:00Z"),
        }))
        .unwrap()
    }

    fn started() -> Event {
        Event::Started {
            branch: "fx/1-a".into(),
            base: "main".into(),
            base_sha: "abc".into(),
            yolo: false,
        }
    }

    #[test]
    fn an_outline_is_parsed_from_its_sections() {
        let outline = parse(BODY).unwrap();
        assert_eq!(outline.outcome, "Parents work end to end.");
        assert_eq!(outline.decided.len(), 2);
        assert_eq!(
            outline.later,
            [
                Later {
                    title: "Explore a parent again".into(),
                    note: Some("once the first three merge".into())
                },
                Later {
                    title: "Name the parent on running rows".into(),
                    note: None
                },
            ]
        );
    }

    #[test]
    fn rendering_then_parsing_gives_the_same_outline_and_keeps_the_original() {
        let outline = parse(BODY).unwrap();
        let rendered = render(&outline, BODY);
        assert_eq!(rendered, BODY);
        assert_eq!(parse(&rendered).unwrap(), outline);
    }

    #[test]
    fn rendering_wraps_a_plain_body_as_the_original() {
        let outline = parse(BODY).unwrap();
        let rendered = render(&outline, "the big idea");
        assert!(rendered.ends_with(
            "<details><summary>Original issue</summary>\n\nthe big idea\n\n</details>\n"
        ));
        assert_eq!(parse(&rendered).unwrap(), outline);
    }

    #[test]
    fn rendering_with_no_body_leaves_out_the_original() {
        let outline = parse(BODY).unwrap();
        let rendered = render(&outline, "");
        assert!(!rendered.contains(ORIGINAL), "{rendered}");
        assert!(
            rendered.ends_with("- Name the parent on running rows\n"),
            "{rendered}"
        );
        assert_eq!(parse(&rendered).unwrap(), outline);
        assert_eq!(render(&outline, &rendered), rendered);
    }

    #[test]
    fn a_body_without_the_marker_or_an_outcome_is_refused() {
        assert!(parse("<!-- fx:issue v1 bug -->\n## Outcome\nx").is_err());
        assert!(parse("<!-- fx:issue v1 explore -->\n## Decided\n- x").is_err());
    }

    #[test]
    fn the_status_reads_exploring_while_nothing_is_filed() {
        assert_eq!(status(&[], 2, true).to_string(), "Exploring");
        assert_eq!(status(&[], 2, false).to_string(), "2 later");
    }

    #[test]
    fn the_status_counts_each_sub_issue_and_leaves_out_zeros() {
        let subs = [
            (issue(&["fx: merged"], true), vec![]),
            (issue(&["fx: building"], false), vec![started()]),
            (issue(&["fx: queued"], false), vec![]),
        ];
        assert_eq!(
            status(&subs, 2, false).to_string(),
            "3 issues · 1 merged · 1 running · 1 queued · 2 later"
        );
        let waiting = [(issue(&["fx: ready"], false), vec![])];
        assert_eq!(
            status(&waiting, 0, false).to_string(),
            "1 issue · 1 waiting"
        );
    }

    #[test]
    fn a_closed_issue_with_a_merged_change_counts_as_merged() {
        let merged = Event::Merged {
            commit: "abc".into(),
        };
        let subs = [
            (issue(&[], true), vec![started(), merged]),
            (issue(&[], true), vec![]),
        ];
        assert_eq!(status(&subs, 0, false).to_string(), "All merged · close it");
    }

    #[test]
    fn all_merged_waits_for_the_later_lines() {
        let subs = [(issue(&["fx: merged"], true), vec![])];
        assert_eq!(status(&subs, 0, false).to_string(), "All merged · close it");
        assert_eq!(
            status(&subs, 1, false).to_string(),
            "1 issue · 1 merged · 1 later"
        );
    }

    #[test]
    fn the_refusal_names_what_to_do_instead() {
        assert_eq!(
            refusal(145, &[]).to_string(),
            "#145 is a parent; explore it instead"
        );
        assert!(
            refusal(145, &[146, 147])
                .to_string()
                .contains("`fx go 146 147`")
        );
    }
}
