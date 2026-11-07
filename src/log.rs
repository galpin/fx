use crate::report::{Finding, Human, LeadCall, Outcome, Resolution, Role, Spec, Stage, Verdict};
use crate::settings::Tier;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

// The commit this binary was built from, `-dirty` when the tree had changes; the package version without git.
pub const FX: &str = env!("FX_COMMIT");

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
pub struct Decision {
    pub spec: Spec,
    pub spec_reason: String,
    pub human: Human,
    pub human_reason: String,
    #[serde(default)]
    pub floors: Vec<String>,
}

pub const ESTIMATE_METHOD: &str = "median of last 10 merged";

// What proposing estimated. A `proposed` event with no estimate at all predates the record.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Estimate {
    Range { low: f64, high: f64, method: String },
    Unavailable { method: String },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Triaged {
        #[serde(deserialize_with = "read_verdict")]
        verdict: Verdict,
        basis: String,
    },
    // The review's decision, with the floors that held it up. Nothing that steers a run reads it.
    Judged {
        #[serde(flatten)]
        decision: Decision,
    },
    // A change begins. Every event after it, until the next, belongs to this change.
    Started {
        branch: String,
        base: String,
        #[serde(default)]
        base_sha: String,
        yolo: bool,
    },
    #[serde(alias = "shaped")]
    Proposed {
        proposal: String,
        summary: String,
        tier: Tier,
        files: Vec<String>,
        #[serde(default)]
        estimate: Option<Estimate>,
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
        #[serde(deserialize_with = "read_role")]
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
        fx: String,
        #[serde(default)]
        findings: Vec<Finding>,
        #[serde(default)]
        resolutions: Vec<Resolution>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        head: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tokens: Option<Tokens>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        model_id: Option<String>,
    },
    // The tail of a failed check's output; the whole of it is in the transcript.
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
    // The draft pull request opened for the change, where the person follows it on GitHub.
    PullOpened {
        url: String,
    },
    MergeStarted,
    Merged {
        commit: String,
    },
    Resumed {
        notes: String,
    },
    Dropped,
    Failed {
        reason: String,
    },
}

// One line of `costs.jsonl`: what one attempt spent, flat, for analysis outside factory.
#[derive(Serialize, Deserialize, Clone)]
pub struct Cost {
    pub at: u64,
    pub project: String,
    pub issue: u64,
    pub attempt: u32,
    pub stage: Stage,
    #[serde(deserialize_with = "read_role")]
    pub role: Role,
    pub agent: String,
    pub model: String,
    pub tier: Tier,
    pub usd: f64,
    pub secs: u64,
    pub outcome: Outcome,
    #[serde(default)]
    pub fx: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens: Option<Tokens>,
    // The exact model the agent ran, when it says; `model` is the alias asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
}

// The other kind of line in `costs.jsonl`: the range proposing estimated. It is not spending.
#[derive(Serialize, Deserialize)]
struct EstimateLine {
    at: u64,
    project: String,
    issue: u64,
    estimate: Range,
}

#[derive(Serialize, Deserialize)]
struct Range {
    low: f64,
    high: f64,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Line {
    Estimate(EstimateLine),
    Cost(Cost),
}

impl Line {
    fn project(&self) -> &str {
        match self {
            Line::Estimate(e) => &e.project,
            Line::Cost(c) => &c.project,
        }
    }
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

    // The attempt's end and its ledger line, together, so the two never disagree.
    pub fn end_attempt(&self, event: Event, cost: Cost) -> Result<()> {
        self.append(cost.issue, event)?;
        append_line(&self.costs, &cost)
    }

    // The proposal and, when it has an estimate, its ledger line, together.
    pub fn propose(&self, issue: u64, event: Event) -> Result<()> {
        let range = match &event {
            Event::Proposed {
                estimate: Some(Estimate::Range { low, high, .. }),
                ..
            } => Some((*low, *high)),
            _ => None,
        };
        self.append(issue, event)?;
        let Some((low, high)) = range else {
            return Ok(());
        };
        append_line(
            &self.costs,
            &EstimateLine {
                at: now(),
                project: self.project.clone(),
                issue,
                estimate: Range { low, high },
            },
        )
    }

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
        let lines = read_lines(&self.costs, |l: &Line| l.project() == self.project)?;
        Ok(lines
            .into_iter()
            .filter_map(|line| match line {
                Line::Cost(cost) => Some(cost),
                Line::Estimate(_) => None,
            })
            .collect())
    }

    pub fn project(&self) -> &str {
        &self.project
    }

    pub fn path(&self) -> &Path {
        &self.events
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
    Ok(())
}

fn read_role<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Role, D::Error> {
    use serde::de::IntoDeserializer;
    let name = String::deserialize(d)?;
    let name = if name == "shaper" { "proposer" } else { &name };
    Role::deserialize(IntoDeserializer::<D::Error>::into_deserializer(name))
}

fn read_verdict<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Verdict, D::Error> {
    let mut verdict = serde_json::Value::deserialize(d)?;
    if let Some(fields) = verdict.as_object_mut()
        && fields.get("state").and_then(|s| s.as_str()) == Some("split")
    {
        fields.insert("state".into(), "explore".into());
    }
    Verdict::deserialize(verdict).map_err(serde::de::Error::custom)
}

fn read_lines<T: for<'de> Deserialize<'de>>(
    path: &Path,
    keep: impl Fn(&T) -> bool,
) -> Result<Vec<T>> {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    file.lock_shared()?;
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    // A line without its newline was cut short by a crash; it never happened.
    let whole = text.rfind('\n').map_or("", |end| &text[..end]);
    let mut out = Vec::new();
    for (n, line) in whole.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
        let value: T = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(e) => bail!(
                "{} line {}: {e}; fix or remove that line",
                path.display(),
                n + 1
            ),
        };
        if keep(&value) {
            out.push(value);
        }
    }
    Ok(out)
}

// The decision triage made: the issue's latest verdict that carries one.
pub fn triaged(events: &[Event]) -> Option<Decision> {
    events.iter().rev().find_map(|e| match e {
        Event::Triaged { verdict, .. } => Some(Decision {
            spec: verdict.spec?,
            spec_reason: verdict.spec_reason.clone(),
            human: verdict.human?,
            human_reason: verdict.human_reason.clone(),
            floors: Vec::new(),
        }),
        _ => None,
    })
}

// The issue's current decision: the latest verdict's, or a later `judged` event of its latest change.
pub fn decision(events: &[Event]) -> Option<Decision> {
    let start = events
        .iter()
        .rposition(|e| matches!(e, Event::Started { .. }))
        .unwrap_or(0);
    for (i, e) in events.iter().enumerate().rev() {
        match e {
            Event::Judged { decision } if i >= start => return Some(decision.clone()),
            Event::Triaged { .. } => return triaged(&events[..=i]),
            _ => {}
        }
    }
    None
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
    use crate::report::Triage;
    use std::fs;

    fn started() -> Event {
        Event::Started {
            branch: "fx/12-a".into(),
            base: "main".into(),
            base_sha: "abc123".into(),
            yolo: false,
        }
    }

    fn home(name: &str) -> PathBuf {
        let home = std::env::temp_dir().join(format!("fx-log-{name}-{}", std::process::id()));
        fs::create_dir_all(&home).unwrap();
        home
    }

    #[test]
    fn the_current_decision_is_the_latest_judged_else_the_latest_verdicts() {
        let verdict = |human| Event::Triaged {
            verdict: Verdict {
                state: Triage::Ready,
                kind: crate::report::Kind::Bug,
                summary: "s".into(),
                questions: Vec::new(),
                notes: String::new(),
                body: None,
                reason: String::new(),
                duplicate_of: None,
                title: None,
                spec: Some(Spec::No),
                spec_reason: "copy".into(),
                human,
                human_reason: "small".into(),
            },
            basis: String::new(),
        };
        let judged = Event::Judged {
            decision: Decision {
                spec: Spec::Yes,
                spec_reason: "new behaviour".into(),
                human: Human::Full,
                human_reason: "wide".into(),
                floors: vec!["Cargo.toml".into()],
            },
        };
        assert_eq!(decision(&[verdict(None)]), None);
        let first = decision(&[verdict(Some(Human::Merge))]).unwrap();
        assert_eq!(first.human, Human::Merge);
        assert!(first.floors.is_empty());
        let events = [verdict(Some(Human::Merge)), judged.clone()];
        assert_eq!(decision(&events).unwrap().human, Human::Full);
        let events = [judged.clone(), verdict(Some(Human::None))];
        assert_eq!(decision(&events).unwrap().human, Human::None);
        let events = [judged, started(), verdict(Some(Human::None))];
        assert_eq!(decision(&events).unwrap().human, Human::None);
        assert_eq!(triaged(&events).unwrap().human, Human::None);
    }

    #[test]
    fn keeps_each_projects_events_apart_in_one_file() {
        let home = home("projects");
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
    fn ignores_a_line_cut_short_and_names_a_bad_one() {
        let home = home("lines");
        let log = Log::new(&home, "o/a");
        log.append(1, Event::Dropped).unwrap();
        let path = home.join("events.jsonl");
        let mut text = fs::read_to_string(&path).unwrap();
        fs::write(&path, format!("{text}{{\"at\":1,\"proj")).unwrap();
        assert_eq!(log.events(1).unwrap(), [Event::Dropped]);
        text.push_str("not json\n");
        fs::write(&path, text).unwrap();
        assert!(log.events(1).unwrap_err().to_string().contains("line 2"));
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn reads_lines_written_before_the_rename() {
        let home = home("old-names");
        fs::write(
            home.join("events.jsonl"),
            concat!(
                "{\"at\":1,\"project\":\"o/a\",\"issue\":1,\"type\":\"shaped\",\"proposal\":\"p\",\"summary\":\"s\",\"tier\":\"standard\",\"files\":[]}\n",
                "{\"at\":2,\"project\":\"o/a\",\"issue\":1,\"type\":\"attempt_started\",\"attempt\":1,\"stage\":\"shape\",\"role\":\"shaper\",\"model\":\"m\"}\n",
            ),
        )
        .unwrap();
        fs::write(
            home.join("costs.jsonl"),
            "{\"at\":3,\"project\":\"o/a\",\"issue\":1,\"attempt\":1,\"stage\":\"shape\",\"role\":\"shaper\",\"agent\":\"a\",\"model\":\"m\",\"tier\":\"standard\",\"usd\":0.5,\"secs\":1,\"outcome\":\"done\"}\n",
        )
        .unwrap();
        let log = Log::new(&home, "o/a");
        let events = log.events(1).unwrap();
        assert!(matches!(events[0], Event::Proposed { .. }));
        assert!(matches!(
            events[1],
            Event::AttemptStarted {
                stage: Stage::Propose,
                role: Role::Proposer,
                ..
            }
        ));
        let cost = &log.costs().unwrap()[0];
        assert_eq!((cost.stage, cost.role), (Stage::Propose, Role::Proposer));
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn reads_verdicts_written_before_split_became_explore() {
        let home = home("old-split");
        fs::write(
            home.join("events.jsonl"),
            concat!(
                "{\"at\":1,\"project\":\"o/a\",\"issue\":1,\"type\":\"triaged\",\"verdict\":{\"state\":\"ready\",\"kind\":\"bug\",\"summary\":\"s\",\"sub_issues\":[]},\"basis\":\"b\"}\n",
                "{\"at\":2,\"project\":\"o/a\",\"issue\":1,\"type\":\"triaged\",\"verdict\":{\"state\":\"split\",\"kind\":\"feature\",\"summary\":\"s\",\"sub_issues\":[{\"title\":\"t\",\"covers\":\"c\"}]},\"basis\":\"b\"}\n",
            ),
        )
        .unwrap();
        let states: Vec<Triage> = Log::new(&home, "o/a")
            .events(1)
            .unwrap()
            .into_iter()
            .map(|e| match e {
                Event::Triaged { verdict, .. } => verdict.state,
                _ => panic!("not a verdict"),
            })
            .collect();
        assert_eq!(states, [Triage::Ready, Triage::Explore]);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn ignores_unknown_fields_on_the_reports_it_stores() {
        let home = home("unknown-fields");
        let question = r#"{"question":"q","extra":1}"#;
        let verdict = format!(
            r#"{{"state":"needs_info","kind":"bug","summary":"s","extra":1,"questions":[{question}]}}"#
        );
        let lines = [
            format!(r#""type":"triaged","verdict":{verdict},"basis":"b""#),
            r#""type":"attempt_ended","attempt":1,"outcome":"findings","summary":"s","usd":0.0,"secs":1,"findings":[{"file":"f","problem":"p","fix":"x","extra":1}],"resolutions":[{"resolution":"fixed","finding":1,"extra":1}]"#.into(),
            format!(r#""type":"led","call":{{"tool":"ask_you","question":{question},"extra":1}}"#),
            r#""type":"led","call":{"tool":"give_up","reason":"r","extra":1}"#.into(),
        ];
        let text: String = lines
            .iter()
            .map(|l| format!("{{\"at\":1,\"project\":\"o/a\",\"issue\":1,{l}}}\n"))
            .collect();
        fs::write(home.join("events.jsonl"), text).unwrap();
        assert_eq!(Log::new(&home, "o/a").events(1).unwrap().len(), lines.len());
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn reads_every_shape_fx_has_ever_written() {
        let home = home("fixtures");
        for (name, text) in [
            (
                "events.jsonl",
                include_str!("../tests/fixtures/events.jsonl"),
            ),
            ("costs.jsonl", include_str!("../tests/fixtures/costs.jsonl")),
        ] {
            let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).collect();
            fs::write(home.join(name), lines.join("\n") + "\n").unwrap();
        }
        let log = Log::new(&home, "o/a");
        let events = log.records().unwrap();
        let costs = log.costs().unwrap();
        assert!(!events.is_empty() && !costs.is_empty());
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn reads_verifier_costs_from_before_the_init_roles() {
        let home = home("old-verifier");
        fs::write(
            home.join("costs.jsonl"),
            "{\"at\":3,\"project\":\"o/a\",\"issue\":0,\"attempt\":1,\"stage\":\"init\",\"role\":\"verifier\",\"agent\":\"a\",\"model\":\"m\",\"tier\":\"standard\",\"usd\":0.5,\"secs\":1,\"outcome\":\"done\"}\n",
        )
        .unwrap();
        let cost = &Log::new(&home, "o/a").costs().unwrap()[0];
        assert_eq!((cost.stage, cost.role), (Stage::Init, Role::Verifier));
        fs::remove_dir_all(home).unwrap();
    }

    fn proposed_with(estimate: Option<Estimate>) -> Event {
        Event::Proposed {
            proposal: "p".into(),
            summary: "s".into(),
            tier: Tier::Standard,
            files: vec![],
            estimate,
        }
    }

    fn range(low: f64, high: f64) -> Estimate {
        Estimate::Range {
            low,
            high,
            method: ESTIMATE_METHOD.into(),
        }
    }

    fn ledger(home: &Path) -> Vec<serde_json::Value> {
        fs::read_to_string(home.join("costs.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    #[test]
    fn a_proposal_with_an_estimate_adds_a_ledger_line() {
        let home = home("estimate");
        let log = Log::new(&home, "o/a");
        log.propose(7, proposed_with(Some(range(1.0, 3.0))))
            .unwrap();
        let lines = ledger(&home);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0]["project"], "o/a");
        assert_eq!(lines[0]["issue"], 7);
        assert_eq!(lines[0]["estimate"]["low"], 1.0);
        assert_eq!(lines[0]["estimate"]["high"], 3.0);
        assert!(lines[0]["at"].is_u64());
        assert_eq!(
            log.events(7).unwrap(),
            [proposed_with(Some(range(1.0, 3.0)))]
        );
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_proposal_without_an_estimate_adds_no_ledger_line() {
        let home = home("no-estimate");
        let log = Log::new(&home, "o/a");
        let none = Estimate::Unavailable {
            method: ESTIMATE_METHOD.into(),
        };
        log.propose(7, proposed_with(Some(none))).unwrap();
        log.propose(8, proposed_with(None)).unwrap();
        assert!(ledger(&home).is_empty());
        assert_eq!(log.events(7).unwrap().len(), 1);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn costs_skip_estimate_lines() {
        let home = home("skip-estimate");
        let attempt = "{\"at\":1,\"project\":\"o/a\",\"issue\":1,\"attempt\":1,\"stage\":\"propose\",\"role\":\"proposer\",\"agent\":\"a\",\"model\":\"m\",\"tier\":\"standard\",\"usd\":0.5,\"secs\":1,\"outcome\":\"done\"}\n";
        let estimate =
            "{\"at\":2,\"project\":\"o/a\",\"issue\":1,\"estimate\":{\"low\":1.0,\"high\":3.0}}\n";
        fs::write(
            home.join("costs.jsonl"),
            format!("{attempt}{estimate}{attempt}"),
        )
        .unwrap();
        let costs = Log::new(&home, "o/a").costs().unwrap();
        assert_eq!(costs.len(), 2);
        assert!(Log::new(&home, "o/b").costs().unwrap().is_empty());
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn proposed_events_round_trip_both_estimates() {
        let home = home("estimates");
        let log = Log::new(&home, "o/a");
        let range = Estimate::Range {
            low: 0.5,
            high: 1.5,
            method: ESTIMATE_METHOD.into(),
        };
        let none = Estimate::Unavailable {
            method: ESTIMATE_METHOD.into(),
        };
        log.append(1, proposed_with(Some(range.clone()))).unwrap();
        log.append(2, proposed_with(Some(none.clone()))).unwrap();
        assert_eq!(log.events(1).unwrap(), [proposed_with(Some(range))]);
        assert_eq!(log.events(2).unwrap(), [proposed_with(Some(none))]);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn old_proposed_and_shaped_events_have_no_estimate_recorded() {
        let home = home("no-estimate-field");
        let line = |kind: &str| {
            format!(
                "{{\"at\":1,\"project\":\"o/a\",\"issue\":1,\"type\":\"{kind}\",\"proposal\":\"p\",\"summary\":\"s\",\"tier\":\"standard\",\"files\":[]}}\n"
            )
        };
        fs::write(
            home.join("events.jsonl"),
            format!("{}{}", line("shaped"), line("proposed")),
        )
        .unwrap();
        let events = Log::new(&home, "o/a").events(1).unwrap();
        assert_eq!(events, [proposed_with(None), proposed_with(None)]);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn reads_lines_written_before_the_fx_build_was_recorded() {
        let home = home("no-fx");
        fs::write(
            home.join("events.jsonl"),
            concat!(
                "{\"at\":1,\"project\":\"o/a\",\"issue\":1,\"type\":\"started\",\"branch\":\"fx/1-a\",\"base\":\"main\",\"yolo\":false}\n",
                "{\"at\":2,\"project\":\"o/a\",\"issue\":1,\"type\":\"attempt_ended\",\"attempt\":1,\"outcome\":\"done\",\"summary\":\"s\",\"usd\":0.5,\"secs\":1}\n",
            ),
        )
        .unwrap();
        fs::write(
            home.join("costs.jsonl"),
            "{\"at\":3,\"project\":\"o/a\",\"issue\":1,\"attempt\":1,\"stage\":\"build\",\"role\":\"builder\",\"agent\":\"a\",\"model\":\"m\",\"tier\":\"standard\",\"usd\":0.5,\"secs\":1,\"outcome\":\"done\"}\n",
        )
        .unwrap();
        let log = Log::new(&home, "o/a");
        let events = log.events(1).unwrap();
        assert!(matches!(&events[0], Event::Started { base_sha, .. } if base_sha.is_empty()));
        assert!(matches!(&events[1], Event::AttemptEnded { fx, .. } if fx.is_empty()));
        assert_eq!(log.costs().unwrap()[0].fx, "");
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_ledger_line_carries_the_fx_build() {
        let home = home("fx-build");
        let log = Log::new(&home, "o/a");
        let cost = Cost {
            at: 1,
            project: "o/a".into(),
            issue: 1,
            attempt: 1,
            stage: Stage::Build,
            role: Role::Builder,
            agent: "a".into(),
            model: "m".into(),
            tier: Tier::Standard,
            usd: 0.5,
            secs: 1,
            outcome: Outcome::Done,
            fx: FX.into(),
            tokens: None,
            model_id: None,
        };
        let ended = Event::AttemptEnded {
            attempt: 1,
            outcome: Outcome::Done,
            summary: "s".into(),
            usd: 0.5,
            secs: 1,
            fx: FX.into(),
            tokens: None,
            model_id: None,
            findings: Vec::new(),
            resolutions: Vec::new(),
            head: String::new(),
        };
        log.end_attempt(ended, cost).unwrap();
        let text = fs::read_to_string(home.join("costs.jsonl")).unwrap();
        let line: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
        assert!(!FX.is_empty());
        assert_eq!(line["fx"], FX);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_head_is_kept_only_when_there_is_one() {
        let ended = |head: &str| Event::AttemptEnded {
            attempt: 1,
            outcome: Outcome::Done,
            summary: "s".into(),
            usd: 0.0,
            secs: 1,
            fx: String::new(),
            findings: Vec::new(),
            resolutions: Vec::new(),
            head: head.into(),
            tokens: None,
            model_id: None,
        };
        let line = |e: &Event| serde_json::to_value(e).unwrap();
        assert_eq!(line(&ended("abc"))["head"], "abc");
        assert!(line(&ended(""))["head"].is_null());
        let old = r#"{"type":"attempt_ended","attempt":1,"outcome":"done","summary":"s","usd":0.5,"secs":1}"#;
        let event: Event = serde_json::from_str(old).unwrap();
        assert!(matches!(event, Event::AttemptEnded { head, .. } if head.is_empty()));
    }

    #[test]
    fn reads_lines_written_before_tokens() {
        let home = home("old-tokens");
        fs::write(
            home.join("events.jsonl"),
            "{\"at\":1,\"project\":\"o/a\",\"issue\":1,\"type\":\"attempt_ended\",\"attempt\":1,\"outcome\":\"done\",\"summary\":\"s\",\"usd\":0.5,\"secs\":1}\n",
        )
        .unwrap();
        fs::write(
            home.join("costs.jsonl"),
            "{\"at\":1,\"project\":\"o/a\",\"issue\":1,\"attempt\":1,\"stage\":\"build\",\"role\":\"builder\",\"agent\":\"a\",\"model\":\"m\",\"tier\":\"standard\",\"usd\":0.5,\"secs\":1,\"outcome\":\"done\"}\n",
        )
        .unwrap();
        let log = Log::new(&home, "o/a");
        assert!(matches!(
            log.events(1).unwrap()[0],
            Event::AttemptEnded {
                tokens: None,
                model_id: None,
                ..
            }
        ));
        let cost = &log.costs().unwrap()[0];
        assert_eq!((cost.tokens, cost.model_id.as_deref()), (None, None));
        assert_eq!(cost.usd, 0.5);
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
}
