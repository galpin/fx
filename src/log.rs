use crate::settings::Tier;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

// One line of `events.jsonl`. Every change's state is a fold of its issue's records.
#[derive(Serialize, Deserialize, Clone)]
pub struct Record {
    pub at: u64,
    pub project: String,
    pub issue: u64,
    #[serde(flatten)]
    pub event: Event,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Triaged {
        verdict: Verdict,
        basis: String,
    },
    // A change begins. Every event after it, until the next, belongs to this change.
    Started {
        branch: String,
        base: String,
        yolo: bool,
    },
    Shaped {
        proposal: String,
        summary: String,
        tier: Tier,
        files: Vec<String>,
    },
    Approved {
        automatic: bool,
    },
    Revised {
        notes: String,
    },
    AttemptStarted {
        attempt: u32,
        stage: Stage,
        role: Role,
        model: String,
    },
    AttemptEnded {
        attempt: u32,
        outcome: Outcome,
        summary: String,
        usd: f64,
        secs: u64,
        #[serde(default)]
        findings: Vec<Finding>,
        #[serde(default)]
        resolutions: Vec<Resolution>,
    },
    Checked {
        failed: Option<String>,
        output: String,
    },
    Led {
        call: LeadCall,
    },
    Answered {
        question: String,
        answer: String,
    },
    WentOn {
        notes: String,
    },
    Messaged {
        message: String,
    },
    Merged {
        commit: String,
    },
    Dropped,
    Failed {
        reason: String,
    },
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Triager,
    Shaper,
    Builder,
    Verifier,
    Reviewer,
    Lead,
    Scribe,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Triage,
    Shape,
    Build,
    Fix,
    Verify,
    Review,
    Lead,
    Message,
    Init,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Done,
    Findings,
    Stuck,
    Interrupted,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Bug,
    Feature,
    Performance,
    Docs,
    Chore,
    Question,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Bug => "bug",
            Kind::Feature => "enhancement",
            Kind::Performance => "performance",
            Kind::Docs => "documentation",
            Kind::Chore => "chore",
            Kind::Question => "question",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Triage {
    Ready,
    NeedsInfo,
    Split,
    NotPlanned,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Verdict {
    pub state: Triage,
    pub kind: Kind,
    pub summary: String,
    #[serde(default)]
    pub questions: Vec<Question>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub sub_issues: Vec<SubIssue>,
    #[serde(default)]
    pub duplicate_of: Option<u64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub question: String,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub recommended: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SubIssue {
    pub title: String,
    pub covers: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub id: u32,
    pub file: String,
    pub problem: String,
    pub fix: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "resolution", rename_all = "snake_case", deny_unknown_fields)]
pub enum Resolution {
    Fixed { finding: u32 },
    Waived { finding: u32, reason: String },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub enum LeadCall {
    RunStep { goal: String },
    WaiveFinding { finding: u32, reason: String },
    AskYou { question: Question },
    GiveUp { reason: String },
}

// One line of `costs.jsonl`: what one attempt spent, flat, for analysis outside factory.
#[derive(Serialize, Deserialize, Clone)]
pub struct Cost {
    pub at: u64,
    pub project: String,
    pub issue: u64,
    pub attempt: u32,
    pub stage: Stage,
    pub role: Role,
    pub agent: String,
    pub model: String,
    pub tier: Tier,
    pub usd: f64,
    pub secs: u64,
    pub outcome: Outcome,
}

pub struct Log {
    events: PathBuf,
    costs: PathBuf,
    project: String,
}

impl Log {
    pub fn new(home: &Path, project: &str) -> Self {
        Log {
            events: home.join("events.jsonl"),
            costs: home.join("costs.jsonl"),
            project: project.to_string(),
        }
    }

    pub fn append(&self, issue: u64, event: Event) -> Result<()> {
        append_line(
            &self.events,
            &Record {
                at: now(),
                project: self.project.clone(),
                issue,
                event,
            },
        )
    }

    pub fn cost(&self, cost: &Cost) -> Result<()> {
        append_line(&self.costs, cost)
    }

    // This project's events, in order.
    pub fn records(&self) -> Result<Vec<Record>> {
        read_lines(&self.events, |r: &Record| r.project == self.project)
    }

    pub fn events(&self, issue: u64) -> Result<Vec<Event>> {
        Ok(self
            .records()?
            .into_iter()
            .filter(|r| r.issue == issue)
            .map(|r| r.event)
            .collect())
    }

    pub fn costs(&self) -> Result<Vec<Cost>> {
        read_lines(&self.costs, |c: &Cost| c.project == self.project)
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

// One whole line per write, under an exclusive lock, so any number of fx processes can share a file.
fn append_line(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut line = serde_json::to_vec(value)?;
    line.push(b'\n');
    let mut file = File::options().create(true).append(true).open(path)?;
    file.lock()?;
    file.write_all(&line)?;
    file.unlock()?;
    Ok(())
}

fn read_lines<T: for<'de> Deserialize<'de>>(
    path: &Path,
    keep: impl Fn(&T) -> bool,
) -> Result<Vec<T>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let value: T =
            serde_json::from_str(line).with_context(|| format!("{}: {line}", path.display()))?;
        if keep(&value) {
            out.push(value);
        }
    }
    Ok(out)
}

// The events of the issue's latest change, from its `Started` on; empty when it has none.
pub fn current(events: &[Event]) -> &[Event] {
    let start = events
        .iter()
        .rposition(|e| matches!(e, Event::Started { .. }));
    start.map_or(&[], |i| &events[i..])
}

// Whether the issue has a change that is neither merged nor dropped.
pub fn live(events: &[Event]) -> bool {
    let change = current(events);
    !change.is_empty()
        && !change
            .iter()
            .any(|e| matches!(e, Event::Merged { .. } | Event::Dropped))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started() -> Event {
        Event::Started {
            branch: "fx/12-a".into(),
            base: "main".into(),
            yolo: false,
        }
    }

    #[test]
    fn keeps_each_projects_events_apart_in_one_file() {
        let home = std::env::temp_dir().join(format!("fx-log-{}", std::process::id()));
        fs::create_dir_all(&home).unwrap();
        let a = Log::new(&home, "o/a");
        let b = Log::new(&home, "o/b");
        a.append(1, started()).unwrap();
        b.append(1, Event::Dropped).unwrap();
        a.append(2, Event::Dropped).unwrap();
        assert_eq!(a.events(1).unwrap(), [started()]);
        assert_eq!(b.events(1).unwrap(), [Event::Dropped]);
        assert_eq!(a.records().unwrap().len(), 2);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_change_is_live_until_merged_or_dropped() {
        assert!(!live(&[]));
        assert!(live(&[started()]));
        assert!(!live(&[started(), Event::Dropped]));
        assert!(live(&[started(), Event::Dropped, started()]));
        assert_eq!(
            current(&[started(), Event::Dropped, started()]),
            [started()]
        );
    }

    #[test]
    fn reads_a_lead_call_and_a_resolution_as_bots_write_them() {
        let call: LeadCall =
            serde_json::from_str(r#"{"tool":"waive_finding","finding":2,"reason":"style only"}"#)
                .unwrap();
        assert_eq!(
            call,
            LeadCall::WaiveFinding {
                finding: 2,
                reason: "style only".into()
            }
        );
        let fixed: Resolution =
            serde_json::from_str(r#"{"resolution":"fixed","finding":1}"#).unwrap();
        assert_eq!(fixed, Resolution::Fixed { finding: 1 });
    }
}
