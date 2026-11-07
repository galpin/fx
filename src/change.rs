use crate::log::{Estimate, Event};
use crate::report::{Finding, LeadCall, Outcome, Question, Resolution, Stage};
use crate::settings::{Limits, Tier};
use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq, Clone)]
pub enum Next {
    Propose { notes: String },
    Approve,
    Build,
    // A builder step for a goal: a fix, your revision, findings, or the lead's.
    Step { goal: String, tier: Tier },
    Checks,
    Verify,
    Checkpoint,
    Review,
    Lead { trouble: String },
    Ask { question: Question },
    Message,
    Merge,
    Merging,
    Failed { reason: String },
    Gone,
}

#[derive(Debug)]
pub struct Change {
    pub next: Next,
    pub branch: String,
    pub base: String,
    pub proposal: Option<String>,
    pub summary: String,
    pub tier: Tier,
    pub files: Vec<String>,
    pub estimate: Option<Estimate>,
    pub calls: u32,
    pub findings: Vec<Finding>,
    pub resolved: HashSet<u32>,
    // Your notes and answers, for every later step.
    pub notes: Vec<String>,
    pub message: Option<String>,
    pub pull: Option<String>,
}

impl Next {
    pub fn name(&self) -> (&'static str, Option<&'static str>, Option<&'static str>) {
        match self {
            Next::Propose { .. } => ("propose", Some("propose"), None),
            Next::Approve => ("approve", Some("propose"), Some("approve")),
            Next::Build => ("build", Some("build"), None),
            Next::Step { .. } => ("step", Some("build"), None),
            Next::Lead { .. } => ("lead", Some("build"), None),
            Next::Ask { .. } => ("ask", Some("build"), Some("ask")),
            Next::Checks => ("checks", Some("check"), None),
            Next::Verify => ("verify", Some("check"), None),
            Next::Checkpoint => ("checkpoint", Some("check"), Some("checkpoint")),
            Next::Review => ("review", Some("review"), None),
            Next::Message => ("message", Some("merge"), None),
            Next::Merge => ("merge", Some("merge"), Some("merge")),
            Next::Merging => ("merging", Some("merge"), None),
            Next::Failed { .. } => ("failed", None, None),
            Next::Gone => ("gone", None, None),
        }
    }
}

impl Change {
    pub fn open_findings(&self) -> Vec<&Finding> {
        self.findings
            .iter()
            .filter(|f| !self.resolved.contains(&f.id))
            .collect()
    }

    pub fn tools(&self, lead_steps: u32) -> Vec<&'static str> {
        if self.calls < lead_steps {
            vec!["run_step", "waive_finding", "ask_you", "give_up"]
        } else {
            vec!["ask_you", "give_up"]
        }
    }
}

// The change the events describe, from its `Started` on. `verify` and `checkpoint` are whether the
// settings ask for a verify step and a checkpoint after the build; `limits` are the settings'.
pub fn fold(events: &[Event], verify: bool, checkpoint: bool, limits: Limits) -> Option<Change> {
    let Some(Event::Started {
        branch, base, yolo, ..
    }) = events.first()
    else {
        return None;
    };
    let mut change = Change {
        next: if *yolo {
            Next::Build
        } else {
            Next::Propose {
                notes: String::new(),
            }
        },
        branch: branch.clone(),
        base: base.clone(),
        proposal: None,
        summary: String::new(),
        tier: Tier::Standard,
        files: Vec::new(),
        estimate: None,
        calls: 0,
        findings: Vec::new(),
        resolved: HashSet::new(),
        notes: Vec::new(),
        message: None,
        pull: None,
    };
    let mut approved = *yolo;
    let (mut verified, mut checkpointed, mut reviewed) = (false, false, false);
    let mut fixes = 0;
    let mut trouble = String::new();
    let mut revisions: Vec<String> = Vec::new();
    let mut stages: HashMap<u32, Stage> = HashMap::new();
    let after_checks = |c: &Change, verified: bool, checkpointed: bool, reviewed: bool| {
        if !c.open_findings().is_empty() {
            Next::Lead {
                trouble: "findings are still open after the fix".into(),
            }
        } else if verify && !verified {
            Next::Verify
        } else if reviewed && c.message.is_some() {
            Next::Merge
        } else if reviewed {
            Next::Message
        } else if checkpoint && !checkpointed {
            Next::Checkpoint
        } else {
            Next::Review
        }
    };
    for event in &events[1..] {
        match event {
            Event::Proposed {
                proposal,
                summary,
                tier,
                files,
                estimate,
            } => {
                change.proposal = Some(proposal.clone());
                change.summary = summary.clone();
                change.tier = *tier;
                change.files = files.clone();
                change.estimate = estimate.clone();
                change.next = Next::Approve;
            }
            Event::Approved { .. } => {
                approved = true;
                change.next = Next::Build;
            }
            Event::Revised { notes } if !approved => {
                revisions.push(notes.clone());
                change.next = Next::Propose {
                    notes: revisions.join("\n"),
                }
            }
            Event::Revised { notes } => {
                change.notes.push(notes.clone());
                checkpointed = false;
                verified = false;
                reviewed = false;
                change.message = None;
                change.next = Next::Step {
                    goal: format!("Make the changes the person asked for: {notes}"),
                    tier: change.tier,
                };
            }
            Event::AttemptStarted { attempt, stage, .. } => {
                stages.insert(*attempt, *stage);
            }
            Event::AttemptEnded {
                attempt,
                outcome,
                summary,
                findings,
                resolutions,
                ..
            } => {
                for r in resolutions {
                    let (Resolution::Fixed { finding } | Resolution::Waived { finding, .. }) = r;
                    change.resolved.insert(*finding);
                }
                let stage = stages.get(attempt).copied().unwrap_or(Stage::Build);
                // Only verify and review raise findings; a builder's would be noise.
                if matches!(stage, Stage::Verify | Stage::Review) {
                    let first = change.findings.len() as u32 + 1;
                    let numbered = findings
                        .iter()
                        .zip(first..)
                        .map(|(f, id)| Finding { id, ..f.clone() });
                    change.findings.extend(numbered);
                }
                change.next = match (stage, outcome) {
                    (_, Outcome::Interrupted)
                    | (
                        Stage::Propose
                        | Stage::Lead
                        | Stage::Message
                        | Stage::Triage
                        | Stage::Init
                        | Stage::Explore,
                        _,
                    ) => {
                        continue;
                    }
                    (_, Outcome::Stuck) => Next::Lead {
                        trouble: format!(
                            "the {} step got stuck: {summary}",
                            format!("{stage:?}").to_lowercase()
                        ),
                    },
                    (Stage::Build | Stage::Fix, _) => Next::Checks,
                    (Stage::Verify, _) => {
                        verified = true;
                        if findings.is_empty() {
                            after_checks(&change, verified, checkpointed, reviewed)
                        } else {
                            fix_findings(&change)
                        }
                    }
                    (Stage::Review, _) => {
                        reviewed = true;
                        if findings.is_empty() {
                            Next::Message
                        } else {
                            verified = false;
                            fix_findings(&change)
                        }
                    }
                };
            }
            Event::Checked { failed: None, .. } => {
                fixes = 0;
                change.next = after_checks(&change, verified, checkpointed, reviewed);
            }
            Event::Checked {
                failed: Some(check),
                output,
            } => {
                fixes += 1;
                change.next = if fixes > limits.fixes {
                    Next::Lead {
                        trouble: format!(
                            "the `{check}` check still fails after {} fixes",
                            limits.fixes
                        ),
                    }
                } else {
                    Next::Step {
                        goal: format!(
                            "The `{check}` check fails. Make it pass by fixing the cause.\n\nIts output ends:\n{output}"
                        ),
                        tier: if fixes == limits.fixes {
                            Tier::Strong
                        } else {
                            change.tier
                        },
                    }
                };
            }
            Event::Led { call } => {
                change.calls += 1;
                change.next = match call {
                    LeadCall::RunStep { goal } => Next::Step {
                        goal: match fix_findings(&change) {
                            Next::Step { goal: list, .. } if !change.open_findings().is_empty() => {
                                format!("{goal}\n\n{list}")
                            }
                            _ => goal.clone(),
                        },
                        tier: change.tier,
                    },
                    LeadCall::WaiveFinding { finding, .. } => {
                        change.resolved.insert(*finding);
                        if change.open_findings().is_empty() {
                            after_checks(&change, verified, checkpointed, reviewed)
                        } else {
                            Next::Lead {
                                trouble: trouble.clone(),
                            }
                        }
                    }
                    LeadCall::AskYou { question } => Next::Ask {
                        question: question.clone(),
                    },
                    LeadCall::GiveUp { reason } => Next::Failed {
                        reason: reason.clone(),
                    },
                };
            }
            Event::Answered { question, answer } => {
                change
                    .notes
                    .push(format!("Asked: {question}\nAnswer: {answer}"));
                change.next = Next::Lead {
                    trouble: trouble.clone(),
                };
            }
            Event::WentOn { notes } => {
                if !notes.is_empty() {
                    change.notes.push(notes.clone());
                }
                checkpointed = true;
                change.next = Next::Review;
            }
            Event::Messaged { message } => {
                change.message = Some(message.clone());
                change.next = Next::Merge;
            }
            Event::Failed { reason } => {
                change.next = Next::Failed {
                    reason: reason.clone(),
                }
            }
            Event::Resumed { notes } if !approved => {
                revisions.push(notes.clone());
                change.next = Next::Propose {
                    notes: revisions.join("\n"),
                }
            }
            Event::Resumed { notes } => {
                change.notes.push(notes.clone());
                change.calls = 0;
                fixes = 0;
                change.next = Next::Lead {
                    trouble: notes.clone(),
                };
            }
            Event::MergeStarted => change.next = Next::Merging,
            Event::PullOpened { url } => change.pull = Some(url.clone()),
            Event::Merged { .. } | Event::Dropped => change.next = Next::Gone,
            Event::Started { .. } | Event::Triaged { .. } | Event::Judged { .. } => {}
        }
        if let Next::Lead { trouble: now } = &change.next {
            trouble = now.clone();
        }
    }
    Some(change)
}

fn fix_findings(change: &Change) -> Next {
    let list: String = change
        .open_findings()
        .iter()
        .map(|f| {
            format!(
                "- finding {}: {}: {} Suggested fix: {}\n",
                f.id, f.file, f.problem, f.fix
            )
        })
        .collect();
    Next::Step {
        goal: format!(
            "Resolve each finding: fix it, or waive it with a reason if it is wrong.\n\n{list}"
        ),
        tier: change.tier,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started(yolo: bool) -> Event {
        Event::Started {
            branch: "fx/12-x".into(),
            base: "main".into(),
            base_sha: String::new(),
            yolo,
        }
    }

    fn attempt(n: u32, stage: Stage, outcome: Outcome, findings: Vec<Finding>) -> [Event; 2] {
        [
            Event::AttemptStarted {
                attempt: n,
                stage,
                role: crate::report::Role::Builder,
                model: "claude/sonnet".into(),
            },
            Event::AttemptEnded {
                attempt: n,
                outcome,
                summary: "s".into(),
                usd: 0.0,
                secs: 0,
                fx: String::new(),
                findings,
                resolutions: Vec::new(),
                head: String::new(),
                tokens: None,
                model_id: None,
            },
        ]
    }

    fn proposed() -> Event {
        Event::Proposed {
            proposal: "fix-x".into(),
            summary: "s".into(),
            tier: Tier::Standard,
            files: vec![],
            estimate: None,
        }
    }

    fn passed() -> Event {
        Event::Checked {
            failed: None,
            output: String::new(),
        }
    }

    fn failed() -> Event {
        Event::Checked {
            failed: Some("test".into()),
            output: "1 failed".into(),
        }
    }

    fn finding(id: u32) -> Finding {
        Finding {
            id,
            file: "a.rs".into(),
            problem: "p".into(),
            fix: "f".into(),
        }
    }

    const LIMITS: Limits = Limits {
        fixes: 2,
        lead_steps: 6,
        files: 20,
        lines: 600,
    };

    fn next(events: &[Event]) -> Next {
        fold(events, false, false, LIMITS).unwrap().next
    }

    #[test]
    fn every_next_has_a_name_and_the_stops_have_a_lane() {
        let question = Question {
            question: "q".into(),
            options: vec![],
            recommended: None,
        };
        let all = [
            Next::Propose {
                notes: String::new(),
            },
            Next::Approve,
            Next::Build,
            Next::Step {
                goal: String::new(),
                tier: Tier::Standard,
            },
            Next::Checks,
            Next::Verify,
            Next::Checkpoint,
            Next::Review,
            Next::Lead {
                trouble: String::new(),
            },
            Next::Ask { question },
            Next::Message,
            Next::Merge,
            Next::Merging,
            Next::Failed {
                reason: String::new(),
            },
            Next::Gone,
        ];
        for next in &all {
            let (_, lane, stop) = next.name();
            assert!(stop.is_none() || lane.is_some(), "{next:?}");
        }
        assert_eq!(Next::Merge.name(), ("merge", Some("merge"), Some("merge")));
        assert_eq!(Next::Gone.name(), ("gone", None, None));
    }

    #[test]
    fn a_judged_event_changes_no_next_step() {
        let mut events = vec![started(false), proposed()];
        let judged = Event::Judged {
            decision: crate::log::Decision {
                spec: crate::report::Spec::No,
                spec_reason: "copy".into(),
                human: crate::report::Human::None,
                human_reason: "tiny".into(),
                floors: Vec::new(),
            },
        };
        let mut with = events.clone();
        let steps = [
            vec![Event::Approved { automatic: false }],
            attempt(1, Stage::Build, Outcome::Done, vec![]).to_vec(),
            vec![passed()],
            attempt(2, Stage::Review, Outcome::Done, vec![]).to_vec(),
        ];
        for step in steps {
            events.extend(step.clone());
            with.extend(step);
            with.push(judged.clone());
            assert_eq!(next(&events), next(&with));
        }
    }

    #[test]
    fn walks_the_fixed_stages_in_order() {
        let mut events = vec![started(false)];
        assert!(matches!(next(&events), Next::Propose { .. }));
        events.push(proposed());
        assert_eq!(next(&events), Next::Approve);
        events.push(Event::Approved { automatic: false });
        assert_eq!(next(&events), Next::Build);
        events.extend(attempt(1, Stage::Build, Outcome::Done, vec![]));
        assert_eq!(next(&events), Next::Checks);
        events.push(passed());
        assert_eq!(next(&events), Next::Review);
        events.extend(attempt(2, Stage::Review, Outcome::Done, vec![]));
        assert_eq!(next(&events), Next::Message);
        events.push(Event::Messaged {
            message: "fix: x".into(),
        });
        assert_eq!(next(&events), Next::Merge);
        events.push(Event::Merged {
            commit: "abc".into(),
        });
        assert_eq!(next(&events), Next::Gone);
    }

    #[test]
    fn merge_started_is_a_step_with_no_stop_until_merged() {
        let mut events = vec![started(true)];
        events.extend(attempt(1, Stage::Build, Outcome::Done, vec![]));
        events.push(passed());
        events.extend(attempt(2, Stage::Review, Outcome::Done, vec![]));
        events.push(Event::Messaged {
            message: "fix: x".into(),
        });
        events.push(Event::MergeStarted);
        let merging = next(&events);
        assert_eq!(merging, Next::Merging);
        assert_eq!(merging.name(), ("merging", Some("merge"), None));
        events.push(Event::Merged {
            commit: "abc".into(),
        });
        assert_eq!(next(&events), Next::Gone);
    }

    #[test]
    fn a_merge_that_fails_is_no_longer_merging() {
        let mut events = vec![started(true)];
        events.extend(attempt(1, Stage::Build, Outcome::Done, vec![]));
        events.push(passed());
        events.push(Event::MergeStarted);
        events.push(failed());
        assert!(matches!(next(&events), Next::Step { .. }));
        events.push(Event::MergeStarted);
        events.push(Event::Failed { reason: "x".into() });
        assert!(matches!(next(&events), Next::Failed { .. }));
    }

    #[test]
    fn verify_and_the_checkpoint_come_between_checks_and_review() {
        let mut events = vec![started(true)];
        events.extend(attempt(1, Stage::Build, Outcome::Done, vec![]));
        events.push(passed());
        assert_eq!(
            fold(&events, true, true, LIMITS).unwrap().next,
            Next::Verify
        );
        events.extend(attempt(2, Stage::Verify, Outcome::Done, vec![]));
        assert_eq!(
            fold(&events, true, true, LIMITS).unwrap().next,
            Next::Checkpoint
        );
        events.push(Event::WentOn {
            notes: String::new(),
        });
        assert_eq!(
            fold(&events, true, true, LIMITS).unwrap().next,
            Next::Review
        );
    }

    #[test]
    fn a_failing_check_gets_two_fixes_the_second_strong_then_the_lead() {
        let mut events = vec![started(true)];
        events.extend(attempt(1, Stage::Build, Outcome::Done, vec![]));
        events.push(failed());
        assert!(matches!(
            next(&events),
            Next::Step {
                tier: Tier::Standard,
                ..
            }
        ));
        events.extend(attempt(2, Stage::Fix, Outcome::Done, vec![]));
        events.push(failed());
        assert!(matches!(
            next(&events),
            Next::Step {
                tier: Tier::Strong,
                ..
            }
        ));
        events.extend(attempt(3, Stage::Fix, Outcome::Done, vec![]));
        events.push(failed());
        assert!(matches!(next(&events), Next::Lead { .. }));
    }

    #[test]
    fn findings_are_fixed_then_checked_before_the_message() {
        let mut events = vec![started(true)];
        events.extend(attempt(1, Stage::Build, Outcome::Done, vec![]));
        events.push(passed());
        events.extend(attempt(
            2,
            Stage::Review,
            Outcome::Findings,
            vec![finding(1)],
        ));
        assert!(matches!(next(&events), Next::Step { .. }));
        let [s, mut e] = attempt(3, Stage::Fix, Outcome::Done, vec![]);
        if let Event::AttemptEnded { resolutions, .. } = &mut e {
            resolutions.push(Resolution::Fixed { finding: 1 });
        }
        events.extend([s, e]);
        assert_eq!(next(&events), Next::Checks);
        events.push(passed());
        assert_eq!(next(&events), Next::Message);
    }

    #[test]
    fn an_open_finding_after_the_fix_goes_to_the_lead_who_may_waive_it() {
        let mut events = vec![started(true)];
        events.extend(attempt(1, Stage::Build, Outcome::Done, vec![]));
        events.push(passed());
        events.extend(attempt(
            2,
            Stage::Review,
            Outcome::Findings,
            vec![finding(1)],
        ));
        events.extend(attempt(3, Stage::Fix, Outcome::Done, vec![]));
        events.push(passed());
        assert!(matches!(next(&events), Next::Lead { .. }));
        events.push(Event::Led {
            call: LeadCall::WaiveFinding {
                finding: 1,
                reason: "style".into(),
            },
        });
        assert_eq!(next(&events), Next::Message);
    }

    #[test]
    fn verify_runs_again_after_review_fixes_and_the_lead_hears_the_findings() {
        let mut events = vec![started(true)];
        events.extend(attempt(1, Stage::Build, Outcome::Done, vec![]));
        events.push(passed());
        events.extend(attempt(2, Stage::Verify, Outcome::Done, vec![]));
        events.extend(attempt(
            3,
            Stage::Review,
            Outcome::Findings,
            vec![finding(0)],
        ));
        events.extend(attempt(4, Stage::Fix, Outcome::Stuck, vec![]));
        let change = fold(&events, true, false, LIMITS).unwrap();
        let Next::Lead { trouble } = &change.next else {
            panic!("{:?}", change.next)
        };
        assert!(trouble.starts_with("the fix step got stuck"), "{trouble}");
        events.push(Event::Led {
            call: LeadCall::RunStep {
                goal: "Try again.".into(),
            },
        });
        let Next::Step { goal, .. } = fold(&events, true, false, LIMITS).unwrap().next else {
            panic!()
        };
        assert!(goal.contains("finding 1: a.rs"), "{goal}");
        let [s, mut e] = attempt(5, Stage::Fix, Outcome::Done, vec![]);
        if let Event::AttemptEnded { resolutions, .. } = &mut e {
            resolutions.push(Resolution::Fixed { finding: 1 });
        }
        events.extend([s, e]);
        events.push(passed());
        assert_eq!(
            fold(&events, true, false, LIMITS).unwrap().next,
            Next::Verify
        );
    }

    #[test]
    fn a_builders_findings_are_ignored() {
        let mut events = vec![started(true)];
        events.extend(attempt(
            1,
            Stage::Build,
            Outcome::Findings,
            vec![finding(0)],
        ));
        events.push(passed());
        assert_eq!(next(&events), Next::Review);
    }

    #[test]
    fn an_interrupted_attempt_runs_again_and_a_stuck_one_goes_to_the_lead() {
        let mut events = vec![started(true)];
        events.extend(attempt(1, Stage::Build, Outcome::Interrupted, vec![]));
        assert_eq!(next(&events), Next::Build);
        events.extend(attempt(2, Stage::Build, Outcome::Stuck, vec![]));
        assert!(matches!(next(&events), Next::Lead { .. }));
    }

    #[test]
    fn the_lead_asks_then_hears_the_answer_and_runs_out_of_budget() {
        let mut events = vec![started(true)];
        events.extend(attempt(1, Stage::Build, Outcome::Stuck, vec![]));
        let question = Question {
            question: "Keep the old API?".into(),
            options: vec!["yes".into(), "no".into()],
            recommended: Some("no".into()),
        };
        events.push(Event::Led {
            call: LeadCall::AskYou {
                question: question.clone(),
            },
        });
        assert_eq!(next(&events), Next::Ask { question });
        events.push(Event::Answered {
            question: "Keep the old API?".into(),
            answer: "no".into(),
        });
        let change = fold(&events, false, false, LIMITS).unwrap();
        let Next::Lead { trouble } = &change.next else {
            panic!("{:?}", change.next)
        };
        assert!(
            trouble.contains("stuck"),
            "the lead still knows what went wrong"
        );
        assert_eq!(change.notes.len(), 1);
        for _ in 1..LIMITS.lead_steps {
            events.push(Event::Led {
                call: LeadCall::RunStep { goal: "g".into() },
            });
        }
        assert_eq!(
            fold(&events, false, false, LIMITS)
                .unwrap()
                .tools(LIMITS.lead_steps),
            ["ask_you", "give_up"]
        );
    }

    #[test]
    fn revising_before_approval_proposes_again_and_after_it_adds_a_step() {
        let mut events = vec![started(false), proposed()];
        events.push(Event::Revised {
            notes: "smaller".into(),
        });
        assert_eq!(
            next(&events),
            Next::Propose {
                notes: "smaller".into()
            }
        );
        events.push(proposed());
        events.push(Event::Approved { automatic: false });
        events.push(Event::Revised {
            notes: "rename it".into(),
        });
        assert!(matches!(next(&events), Next::Step { .. }));
    }

    #[test]
    fn resuming_a_build_failure_returns_to_the_lead_with_a_fresh_budget() {
        let mut events = vec![
            started(false),
            proposed(),
            Event::Approved { automatic: false },
        ];
        for _ in 0..LIMITS.lead_steps {
            events.push(Event::Led {
                call: LeadCall::RunStep { goal: "g".into() },
            });
        }
        events.push(Event::Led {
            call: LeadCall::GiveUp {
                reason: "stuck".into(),
            },
        });
        assert!(matches!(next(&events), Next::Failed { .. }));
        events.push(Event::Resumed {
            notes: "try the other way".into(),
        });
        let change = fold(&events, false, false, LIMITS).unwrap();
        assert_eq!(
            change.next,
            Next::Lead {
                trouble: "try the other way".into()
            }
        );
        assert_eq!(change.notes, ["try the other way"]);
        assert_eq!(change.calls, 0);
    }

    #[test]
    fn resuming_a_proposal_failure_proposes_again_with_the_notes() {
        let events = vec![
            started(false),
            Event::Failed {
                reason: "invalid".into(),
            },
            Event::Resumed {
                notes: "keep it small".into(),
            },
        ];
        assert_eq!(
            next(&events),
            Next::Propose {
                notes: "keep it small".into()
            }
        );
    }

    #[test]
    fn one_fix_allowed_runs_it_on_strong_then_the_lead_decides() {
        let one = Limits {
            fixes: 1,
            lead_steps: 6,
            files: 20,
            lines: 600,
        };
        let mut events = vec![
            started(false),
            proposed(),
            Event::Approved { automatic: false },
        ];
        events.push(Event::Checked {
            failed: Some("test".into()),
            output: "boom".into(),
        });
        let Next::Step { tier, .. } = fold(&events, false, false, one).unwrap().next else {
            panic!("expected a fix")
        };
        assert_eq!(tier, Tier::Strong);
        events.push(Event::Checked {
            failed: Some("test".into()),
            output: "boom".into(),
        });
        let Next::Lead { trouble } = fold(&events, false, false, one).unwrap().next else {
            panic!("expected the lead")
        };
        assert!(trouble.contains("after 1 fixes"), "{trouble}");
    }
}
