use crate::git::git;
use crate::log::{self, Event, Record};
use crate::report::Human;
use crate::{Ctx, out};
use anyhow::Result;
use std::collections::BTreeMap;
use std::path::Path;

const WINDOW: u64 = 14 * 24 * 60 * 60 * 1000;
const LEVELS: [Human; 3] = [Human::None, Human::Merge, Human::Full];
const HEADER: [&str; 7] = [
    "LEVEL",
    "DECIDED",
    "RIGHT",
    "FALSE SAFE",
    "FALSE UNSAFE",
    "UNSCORED",
    "HIT RATE",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Score {
    Right,
    FalseSafe,
    FalseUnsafe,
    Unscored,
}

// A revert commit or a follow-up issue: when it was made (ms), what it says, and for an issue, its own number.
#[derive(Clone, Debug)]
pub struct Mention {
    pub at: u64,
    pub text: String,
    pub issue: Option<u64>,
}

pub fn score(
    records: &[Record],
    reverts: &[Mention],
    followups: &[Mention],
) -> Vec<(Human, Score)> {
    let mut by_issue: BTreeMap<u64, Vec<&Record>> = BTreeMap::new();
    for record in records {
        by_issue.entry(record.issue).or_default().push(record);
    }
    let mut scored = Vec::new();
    for (issue, own) in &by_issue {
        let starts = own
            .iter()
            .enumerate()
            .filter(|(_, r)| matches!(r.event, Event::Started { .. }))
            .map(|(i, _)| i);
        let starts: Vec<usize> = starts.collect();
        for (n, &start) in starts.iter().enumerate() {
            let end = starts.get(n + 1).copied().unwrap_or(own.len());
            let Some((human, at)) = decided(&own[..end], start) else {
                continue;
            };
            let numbers = numbers(*issue, &own[start..end]);
            let mut score = outcome(human, &own[start..end]);
            if score == Score::Right && human != Human::Full {
                let names = |mention: &Mention| {
                    mention.issue != Some(*issue)
                        && (at..=at + WINDOW).contains(&mention.at)
                        && numbers.iter().any(|n| names(&mention.text, *n))
                };
                if reverts.iter().chain(followups).any(names) {
                    score = Score::FalseSafe;
                }
            }
            scored.push((human, score));
        }
    }
    scored
}

// The change's current decision and the time of the event that set it, given the issue's records up to the change's end.
fn decided(records: &[&Record], start: usize) -> Option<(Human, u64)> {
    let events: Vec<Event> = records.iter().map(|r| r.event.clone()).collect();
    let decision = log::decision(&events)?;
    let setter = records
        .iter()
        .enumerate()
        .rev()
        .find(|(i, r)| match r.event {
            Event::Judged { .. } => *i >= start,
            Event::Triaged { .. } => true,
            _ => false,
        })?;
    Some((decision.human, setter.1.at))
}

fn outcome(human: Human, change: &[&Record]) -> Score {
    let has = |f: fn(&Event) -> bool| change.iter().any(|r| f(&r.event));
    let asked = has(|e| matches!(e, Event::Revised { .. } | Event::Resumed { .. }));
    let dropped = has(|e| matches!(e, Event::Dropped));
    let approved = has(|e| matches!(e, Event::Approved { automatic: false }));
    let merged = has(|e| matches!(e, Event::Merged { .. }));
    match (human, dropped || asked, approved, merged) {
        (Human::Full, true, ..) => Score::Right,
        (_, true, ..) => Score::FalseSafe,
        (Human::Full, false, true, _) => Score::FalseUnsafe,
        (_, false, true, true) => Score::Right,
        _ => Score::Unscored,
    }
}

fn numbers(issue: u64, change: &[&Record]) -> Vec<u64> {
    let pulls = change.iter().filter_map(|r| match &r.event {
        Event::PullOpened { url } => url.rsplit('/').next()?.parse().ok(),
        _ => None,
    });
    std::iter::once(issue).chain(pulls).collect()
}

fn names(text: &str, number: u64) -> bool {
    let tag = format!("#{number}");
    text.match_indices(&tag).any(|(at, _)| {
        !text[at + tag.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
    })
}

pub fn report(ctx: &Ctx) -> Result<()> {
    let records = ctx.log.records()?;
    let mut scored = score(&records, &[], &[]);
    if scored.is_empty() {
        out::step("No gate decisions recorded");
        return Ok(());
    }
    if scored
        .iter()
        .any(|(human, score)| *human != Human::Full && *score == Score::Right)
    {
        let reverts = reverts(&ctx.project.root, &records).unwrap_or_else(|e| {
            out::failed(&format!("scored without reverts: {e:#}"));
            Vec::new()
        });
        let followups = followups(ctx).unwrap_or_else(|e| {
            out::failed(&format!("scored without follow-up issues: {e:#}"));
            Vec::new()
        });
        scored = score(&records, &reverts, &followups);
    }
    let widths = [7, 7, 5, 10, 12, 8, 8];
    out::row(&HEADER.map(String::from), &widths, "", false);
    for level in LEVELS {
        let at: Vec<Score> = scored
            .iter()
            .filter(|(human, _)| *human == level)
            .map(|(_, score)| *score)
            .collect();
        let count = |wanted| at.iter().filter(|s| **s == wanted).count();
        let (right, safe, unsafe_) = (
            count(Score::Right),
            count(Score::FalseSafe),
            count(Score::FalseUnsafe),
        );
        let hit = match right + safe + unsafe_ {
            0 => "-".to_string(),
            all => format!("{:.0}%", 100.0 * right as f64 / all as f64),
        };
        let cells = [
            level.name().to_string(),
            at.len().to_string(),
            right.to_string(),
            safe.to_string(),
            unsafe_.to_string(),
            count(Score::Unscored).to_string(),
            hit,
        ];
        out::total(&cells, &widths);
    }
    Ok(())
}

fn reverts(root: &Path, records: &[Record]) -> Result<Vec<Mention>> {
    let Some(base) = records.iter().rev().find_map(|r| match &r.event {
        Event::Started { base, .. } => Some(base.as_str()),
        _ => None,
    }) else {
        return Ok(Vec::new());
    };
    let log = git(root, &["log", "--format=%ct%x1f%B%x1e", base])?;
    Ok(log
        .split('\x1e')
        .filter_map(|commit| {
            let (secs, message) = commit.trim().split_once('\x1f')?;
            if !message.starts_with("Revert") {
                return None;
            }
            Some(Mention {
                at: secs.parse::<u64>().ok()? * 1000,
                text: message.to_string(),
                issue: None,
            })
        })
        .collect())
}

fn followups(ctx: &Ctx) -> Result<Vec<Mention>> {
    Ok(ctx
        .gh
        .list("all")?
        .into_iter()
        .filter(|issue| issue.has("bug"))
        .filter_map(|issue| {
            Some(Mention {
                at: iso_ms(&issue.created_at)?,
                text: format!("{}\n{}", issue.title, issue.body),
                issue: Some(issue.number),
            })
        })
        .collect())
}

// Milliseconds since the epoch of a UTC timestamp such as `2026-10-20T09:00:00Z`.
fn iso_ms(text: &str) -> Option<u64> {
    let field = |from: usize, to: usize| text.get(from..to)?.parse::<i64>().ok();
    let (year, month, day) = (field(0, 4)?, field(5, 7)?, field(8, 10)?);
    let (hour, minute, second) = (field(11, 13)?, field(14, 16)?, field(17, 19)?);
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    u64::try_from(((days * 24 + hour) * 60 + minute) * 60 + second)
        .ok()
        .map(|secs| secs * 1000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Spec;

    const DAY: u64 = 24 * 60 * 60 * 1000;

    fn record(issue: u64, at: u64, event: Event) -> Record {
        Record {
            at,
            project: "test/app".into(),
            issue,
            event,
        }
    }

    fn started() -> Event {
        Event::Started {
            branch: "fx/1-a".into(),
            base: "main".into(),
            base_sha: String::new(),
            yolo: false,
        }
    }

    fn judged(human: Human) -> Event {
        Event::Judged {
            decision: log::Decision {
                spec: Spec::No,
                spec_reason: "r".into(),
                human,
                human_reason: "r".into(),
                floors: Vec::new(),
            },
        }
    }

    fn change(human: Human, moves: Vec<Event>) -> Vec<Record> {
        let mut events = vec![started(), judged(human)];
        events.extend(moves);
        events
            .into_iter()
            .enumerate()
            .map(|(i, e)| record(1, 1000 * (i as u64 + 1), e))
            .collect()
    }

    fn approved() -> Event {
        Event::Approved { automatic: false }
    }

    fn merged() -> Event {
        Event::Merged {
            commit: "abc".into(),
        }
    }

    fn revised() -> Event {
        Event::Revised { notes: "n".into() }
    }

    fn pull(number: u64) -> Event {
        Event::PullOpened {
            url: format!("https://github.com/test/app/pull/{number}"),
        }
    }

    fn only(records: &[Record]) -> Score {
        let scored = score(records, &[], &[]);
        assert_eq!(scored.len(), 1);
        scored[0].1
    }

    fn mention(at: u64, text: &str) -> Mention {
        Mention {
            at,
            text: text.into(),
            issue: None,
        }
    }

    #[test]
    fn a_decision_scores_by_what_the_person_did() {
        use Human::{Full, Merge, None};
        use Score::*;
        let table = [
            (None, vec![revised()], FalseSafe),
            (Merge, vec![Event::Resumed { notes: "n".into() }], FalseSafe),
            (Merge, vec![Event::Dropped], FalseSafe),
            (Full, vec![revised()], Right),
            (Full, vec![Event::Dropped], Right),
            (None, vec![approved(), merged()], Right),
            (Merge, vec![approved(), merged()], Right),
            (Full, vec![approved(), merged()], FalseUnsafe),
            (Full, vec![approved()], FalseUnsafe),
            (Merge, vec![approved()], Unscored),
            (Merge, vec![approved(), revised(), merged()], FalseSafe),
            (None, vec![Event::Approved { automatic: true }], Unscored),
            (Full, vec![Event::Approved { automatic: true }], Unscored),
            (Merge, vec![], Unscored),
        ];
        for (human, moves, want) in table {
            let records = change(human, moves.clone());
            assert_eq!(only(&records), want, "{human:?} {moves:?}");
        }
    }

    #[test]
    fn a_change_with_no_decision_or_no_start_is_not_scored() {
        let records = vec![
            record(1, 1, started()),
            record(1, 2, approved()),
            record(2, 3, judged(Human::None)),
        ];
        assert!(score(&records, &[], &[]).is_empty());
    }

    #[test]
    fn a_later_judgement_replaces_an_earlier_one() {
        let mut records = change(Human::None, vec![approved()]);
        records.push(record(1, 9000, judged(Human::Full)));
        assert_eq!(
            score(&records, &[], &[]),
            vec![(Human::Full, Score::FalseUnsafe)]
        );
    }

    #[test]
    fn each_change_of_an_issue_is_scored_alone() {
        let mut records = change(Human::Merge, vec![approved(), merged()]);
        records.extend(
            change(Human::None, vec![Event::Dropped])
                .into_iter()
                .map(|mut r| {
                    r.at += 100_000;
                    r
                }),
        );
        assert_eq!(
            score(&records, &[], &[]),
            vec![
                (Human::Merge, Score::Right),
                (Human::None, Score::FalseSafe)
            ]
        );
    }

    fn landed(human: Human) -> Vec<Record> {
        change(human, vec![pull(251), approved(), merged()])
    }

    #[test]
    fn a_revert_naming_the_pull_request_within_the_window_counts_against() {
        let revert = mention(3 * DAY, r#"Revert "feat: x (#251)""#);
        let scored = score(&landed(Human::None), &[revert], &[]);
        assert_eq!(scored, vec![(Human::None, Score::FalseSafe)]);
    }

    #[test]
    fn a_revert_naming_the_issue_counts_against() {
        let revert = mention(DAY, "Revert x\n\nthis reverts #1");
        let scored = score(&landed(Human::Merge), &[revert], &[]);
        assert_eq!(scored, vec![(Human::Merge, Score::FalseSafe)]);
    }

    #[test]
    fn a_revert_outside_the_window_or_naming_another_number_does_not() {
        let late = mention(15 * DAY + 2000, "Revert (#251)");
        let other = mention(3 * DAY, "Revert (#2510)");
        let before = mention(1, "Revert (#251)");
        let day_14 = mention(14 * DAY + 2000, "Revert (#251)");
        let records = landed(Human::None);
        assert_eq!(
            score(&records, &[late, other, before], &[]),
            vec![(Human::None, Score::Right)]
        );
        assert_eq!(
            score(&records, &[day_14], &[]),
            vec![(Human::None, Score::FalseSafe)]
        );
    }

    #[test]
    fn a_follow_up_issue_counts_but_not_the_changes_own() {
        let follow = Mention {
            at: 2 * DAY,
            text: "broke after #1".into(),
            issue: Some(300),
        };
        let own = Mention {
            issue: Some(1),
            ..follow.clone()
        };
        let records = landed(Human::Merge);
        assert_eq!(
            score(&records, &[], &[follow]),
            vec![(Human::Merge, Score::FalseSafe)]
        );
        assert_eq!(
            score(&records, &[], &[own]),
            vec![(Human::Merge, Score::Right)]
        );
    }

    #[test]
    fn evidence_changes_nothing_but_a_right_none_or_merge() {
        let revert = mention(DAY, "Revert (#1)");
        let full = change(Human::Full, vec![approved(), merged()]);
        assert_eq!(
            score(&full, std::slice::from_ref(&revert), &[]),
            vec![(Human::Full, Score::FalseUnsafe)]
        );
        let revised = change(Human::None, vec![revised()]);
        assert_eq!(
            score(&revised, &[revert], &[]),
            vec![(Human::None, Score::FalseSafe)]
        );
    }

    #[test]
    fn a_number_is_named_only_when_no_digit_follows() {
        assert!(names("fixes #12", 12));
        assert!(names("#12, #13", 12));
        assert!(names("a #1 and #12", 12));
        assert!(!names("fixes #123", 12));
        assert!(!names("fixes 12", 12));
    }

    #[test]
    fn timestamps_read_as_utc_milliseconds() {
        assert_eq!(iso_ms("1970-01-01T00:00:01Z"), Some(1000));
        assert_eq!(iso_ms("2026-10-20T09:00:00Z"), Some(1_792_486_800_000));
        assert_eq!(iso_ms("2024-03-01T00:00:00Z"), Some(1_709_251_200_000));
        assert_eq!(iso_ms("soon"), None);
    }
}
