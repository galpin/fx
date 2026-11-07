mod sandbox;

use sandbox::{Sandbox, text};
use serde_json::{Value, json};
use std::fs;
use std::process::Command;

const DECIDED: u64 = 1_792_486_800_000;

fn record(at: u64, issue: u64, event: Value) -> String {
    let mut line = json!({ "at": at, "project": "test/app", "issue": issue });
    line.as_object_mut()
        .unwrap()
        .extend(event.as_object().unwrap().clone());
    line.to_string()
}

fn landed(issue: u64, human: &str, pull: u64) -> Vec<String> {
    let started = json!({ "type": "started", "branch": "b", "base": "main", "yolo": false });
    let judged = json!({
        "type": "judged", "spec": "no", "spec_reason": "r",
        "human": human, "human_reason": "r"
    });
    let pulled =
        json!({ "type": "pull_opened", "url": format!("https://github.com/test/app/pull/{pull}") });
    let approved = json!({ "type": "approved", "automatic": false });
    let merged = json!({ "type": "merged", "commit": "abc" });
    [started, judged, pulled, approved, merged]
        .into_iter()
        .enumerate()
        .map(|(i, event)| record(DECIDED + i as u64, issue, event))
        .collect()
}

fn write(sandbox: &Sandbox, lines: Vec<String>) {
    fs::write(sandbox.home.join("events.jsonl"), lines.join("\n") + "\n").unwrap();
}

fn rows(shown: &str) -> Vec<Vec<&str>> {
    shown
        .lines()
        .map(|l| l.split_whitespace().collect())
        .collect()
}

fn revert(sandbox: &Sandbox, message: &str, date: &str) {
    let status = Command::new("git")
        .arg("-C")
        .arg(&sandbox.repo)
        .args(["commit", "-q", "--allow-empty", "-m", message])
        .env("GIT_COMMITTER_DATE", date)
        .status()
        .unwrap();
    assert!(status.success());
}

fn bug(created: &str) -> Value {
    json!([{
        "number": 40, "title": "Broke after #1", "body": "", "labels": ["bug"],
        "createdAt": created
    }])
}

#[test]
fn the_report_scores_each_level_and_counts_a_revert_against_the_decision() {
    let sandbox = Sandbox::new(json!([]));
    let mut lines = landed(1, "merge", 11);
    lines.extend(landed(2, "merge", 12));
    lines.extend(landed(3, "full", 13));
    write(&sandbox, lines);
    revert(
        &sandbox,
        "Revert \"feat: two (#12)\"",
        "2026-10-22T09:00:00Z",
    );
    revert(
        &sandbox,
        "Revert \"feat: late (#11)\"",
        "2026-11-20T09:00:00Z",
    );
    let out = sandbox.fx(&["gate", "report"]);
    assert!(out.status.success(), "{}", text(&out));
    let shown = text(&out);
    assert!(!shown.contains('\x1b'), "{shown}");
    let table = rows(&shown);
    assert_eq!(table[0][0], "LEVEL");
    assert_eq!(table[1], ["none", "0", "0", "0", "0", "0", "-"]);
    assert_eq!(table[2], ["merge", "2", "1", "1", "0", "0", "50%"]);
    assert_eq!(table[3], ["full", "1", "0", "0", "1", "0", "0%"]);
}

#[test]
fn a_bug_issue_naming_the_change_within_the_window_counts_against_it() {
    let sandbox = Sandbox::new(bug("2026-10-22T09:00:00Z"));
    write(&sandbox, landed(1, "none", 11));
    let out = sandbox.fx(&["gate", "report"]);
    assert_eq!(
        rows(&text(&out))[1],
        ["none", "1", "0", "1", "0", "0", "0%"]
    );

    let sandbox = Sandbox::new(bug("2026-11-05T09:01:00Z"));
    write(&sandbox, landed(1, "none", 11));
    let out = sandbox.fx(&["gate", "report"]);
    assert_eq!(
        rows(&text(&out))[1],
        ["none", "1", "1", "0", "0", "0", "100%"]
    );
}

#[test]
fn with_no_decisions_it_says_so() {
    let sandbox = Sandbox::new(json!([]));
    let out = sandbox.fx(&["gate", "report"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("No gate decisions recorded"),
        "{}",
        text(&out)
    );
}

#[test]
fn gate_is_listed_in_help() {
    let sandbox = Sandbox::new(json!([]));
    let out = sandbox.fx(&["--help"]);
    assert!(text(&out).contains("gate"), "{}", text(&out));
}
