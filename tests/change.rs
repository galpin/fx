mod sandbox;

use sandbox::{Sandbox, git, text};
use serde_json::{Value, json};

fn report(value: Value) -> String {
    format!("Done.\n```json\n{value}\n```\n")
}

fn ready_bug() -> Value {
    json!({
        "when": "You are factory's triager",
        "reply": report(json!({
            "state": "ready", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "A retry sends twice.",
            "body": "<!-- fx:issue v1 bug -->\n## Summary\nA retry sends twice."
        }))
    })
}

fn proposer() -> Value {
    json!({
        "when": "You are factory's proposer",
        "writes": [
            { "path": "openspec/changes/send-once/proposal.md",
              "content": "## Why\n\nA retry sends a reminder twice.\n\n## What Changes\n\n- Send each reminder once.\n" },
            { "path": "openspec/changes/send-once/tasks.md", "content": "## 1. Send once\n\n- [ ] 1.1 Claim before sending\n" },
            { "path": "openspec/changes/send-once/specs/delivery/spec.md",
              "content": "## ADDED Requirements\n\n### Requirement: One send per reminder\n\nDelivery SHALL send each reminder once, retried or not.\n\n#### Scenario: A retry\n- **WHEN** a send is retried\n- **THEN** the reminder is sent once\n" }
        ],
        "reply": report(json!({
            "proposal": "send-once", "summary": "Send each reminder once.", "tier": "standard",
            "files": ["src/send.js"]
        }))
    })
}

fn builder() -> Value {
    json!({
        "when": "You are factory's builder",
        "writes": [{ "path": "src/send.js", "content": "export const send = () => 1;\n" }],
        "commit": "fix: send once",
        "reply": report(json!({ "outcome": "done", "summary": "Sent once." }))
    })
}

fn reviewer(findings: Value) -> Value {
    json!({
        "when": "You are factory's reviewer",
        "reply": report(json!({
            "summary": "Looks right.", "findings": findings,
            "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines"
        }))
    })
}

fn scribe() -> Value {
    json!({
        "when": "You are factory's scribe",
        "reply": report(json!({ "message": "fix(delivery): send each reminder once\n\nA retry sent it again." }))
    })
}

fn sandbox(turns: Value) -> Sandbox {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Reminders send twice", "body": "after a retry" }
    ]));
    sandbox.script(turns);
    sandbox.settings(json!({ "checks": { "test": "test -f src/send.js" } }));
    sandbox
}

fn types(sandbox: &Sandbox) -> Vec<String> {
    sandbox
        .events()
        .iter()
        .map(|e| e["type"].as_str().unwrap().to_string())
        .filter(|t| !t.starts_with("attempt"))
        .collect()
}

#[test]
fn a_proposal_that_says_explore_makes_the_issue_a_parent_and_drops_the_change() {
    let sandbox = sandbox(json!([
        ready_bug(),
        {
            "when": "You are factory's proposer",
            "reply": report(json!({
                "summary": "Too big.", "explore": "It needs a new store and a new UI."
            }))
        }
    ]));
    let out = sandbox.fx(&["go", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    let labels = sandbox.labels(12);
    assert!(
        labels.contains(&"fx: parent".into()) && !labels.contains(&"fx: needs you".into()),
        "{labels:?}"
    );
    let issue = sandbox.issue(12);
    let comment = issue["comments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .find(|c| c.contains("too big for one change"))
        .expect("an explore comment");
    assert!(
        comment.starts_with("**This issue is too big for one change.** It needs a new store and a new UI. Explore it in `fx ui` to break it down."),
        "{comment}"
    );
    assert!(!sandbox.home.join("test__app/worktrees/12").exists());
    assert_eq!(types(&sandbox).last().unwrap(), "dropped");
}

#[test]
fn a_proposal_with_both_a_name_and_explore_is_sent_back() {
    let sandbox = sandbox(json!([
        ready_bug(),
        {
            "when": "You are factory's proposer",
            "reply": report(json!({ "proposal": "x", "summary": "s", "explore": "big" }))
        },
        {
            "when": "not both",
            "reply": report(json!({ "summary": "Too big.", "explore": "big" }))
        }
    ]));
    let out = sandbox.fx(&["go", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(sandbox.labels(12).contains(&"fx: parent".into()));
}

#[test]
fn proposes_then_waits_for_approval_without_a_terminal() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    let out = sandbox.fx(&["go", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("waits for your approval"),
        "{}",
        text(&out)
    );
    let labels = sandbox.labels(12);
    assert!(
        labels.contains(&"fx: proposed".into()) && labels.contains(&"fx: needs you".into()),
        "{labels:?}"
    );
    let worktree = sandbox.home.join("test__app/worktrees/12");
    assert_eq!(
        git(&worktree, &["log", "-1", "--format=%s"]),
        "docs(openspec): propose #12"
    );
    assert_eq!(
        types(&sandbox),
        ["triaged", "started", "proposed", "pull_opened"]
    );
    let pulls = pulls(&sandbox);
    assert_eq!(pulls[0]["isDraft"], true);
    assert_eq!(pulls[0]["base"], "main");
    let url = "https://github.com/test/app/pull/1";
    let opened: Vec<Value> = sandbox
        .events()
        .into_iter()
        .filter(|e| e["type"] == "pull_opened")
        .collect();
    assert_eq!(opened[0]["url"], url);
    assert_eq!(text(&out).matches(url).count(), 2, "{}", text(&out));
    assert_eq!(
        git(
            &sandbox.origin(),
            &["rev-parse", "fx/12-reminders-send-twice"]
        ),
        git(&worktree, &["rev-parse", "HEAD"])
    );
}

fn merged_history(sandbox: &Sandbox, changes: u64) {
    let mut events = String::new();
    let mut costs = String::new();
    for issue in 1..=changes {
        events.push_str(&format!(
            "{{\"at\":1,\"project\":\"test/app\",\"issue\":{issue},\"type\":\"merged\",\"commit\":\"c\"}}\n"
        ));
        costs.push_str(&format!(
            "{{\"at\":1,\"project\":\"test/app\",\"issue\":{issue},\"attempt\":1,\"stage\":\"build\",\"role\":\"builder\",\"agent\":\"claude\",\"model\":\"m\",\"tier\":\"standard\",\"usd\":2.0,\"secs\":1,\"outcome\":\"done\"}}\n"
        ));
    }
    costs.push_str(
        "{\"at\":1,\"project\":\"test/app\",\"issue\":12,\"attempt\":1,\"stage\":\"triage\",\"role\":\"triager\",\"agent\":\"claude\",\"model\":\"m\",\"tier\":\"standard\",\"usd\":0.4,\"secs\":1,\"outcome\":\"done\"}\n",
    );
    std::fs::write(sandbox.home.join("events.jsonl"), events).unwrap();
    std::fs::write(sandbox.home.join("costs.jsonl"), costs).unwrap();
}

fn ledger(sandbox: &Sandbox) -> Vec<Value> {
    std::fs::read_to_string(sandbox.home.join("costs.jsonl"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn estimate_lines(sandbox: &Sandbox) -> Vec<Value> {
    ledger(sandbox)
        .into_iter()
        .filter(|l| l.get("estimate").is_some())
        .collect()
}

#[test]
fn proposing_with_five_merged_changes_records_the_estimate_and_totals_ignore_it() {
    let sandbox = sandbox(json!([ready_bug(), proposer(), proposer()]));
    merged_history(&sandbox, 5);
    let before = text(&sandbox.fx(&["issues"]));
    assert!(before.contains("$0.40"), "{before}");
    let out = sandbox.fx(&["go", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    let lines = estimate_lines(&sandbox);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["project"], "test/app");
    assert_eq!(lines[0]["issue"], 12);
    assert_eq!(lines[0]["estimate"]["low"], 1.0);
    assert_eq!(lines[0]["estimate"]["high"], 3.0);
    let proposed: Vec<Value> = sandbox
        .events()
        .into_iter()
        .filter(|e| e["type"] == "proposed")
        .collect();
    assert_eq!(proposed[0]["estimate"]["low"], 1.0);
    assert_eq!(proposed[0]["estimate"]["high"], 3.0);
    let spent: f64 = ledger(&sandbox)
        .iter()
        .filter(|l| l["issue"] == 12)
        .filter_map(|l| l["usd"].as_f64())
        .sum();
    let after = text(&sandbox.fx(&["issues"]));
    assert!(after.contains(&format!("${spent:.2}")), "{after}");
    assert!(
        text(&out).contains("estimate $1.00 to $3.00"),
        "{}",
        text(&out)
    );
}

#[test]
fn a_revised_proposal_adds_a_second_estimate_line() {
    let sandbox = sandbox(json!([ready_bug(), proposer(), proposer()]));
    merged_history(&sandbox, 5);
    assert!(sandbox.fx(&["go", "12"]).status.success());
    let revised = "{\"at\":9,\"project\":\"test/app\",\"issue\":12,\"type\":\"revised\",\"notes\":\"smaller\"}\n";
    let path = sandbox.home.join("events.jsonl");
    let mut events = std::fs::read_to_string(&path).unwrap();
    events.push_str(revised);
    std::fs::write(&path, events).unwrap();
    let out = sandbox.fx(&["go", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    let lines = estimate_lines(&sandbox);
    assert_eq!(lines.len(), 2, "{}", text(&out));
    assert_eq!(lines[0]["estimate"], lines[1]["estimate"]);
}

#[test]
fn proposing_with_fewer_than_five_merged_changes_records_no_estimate() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    merged_history(&sandbox, 4);
    let out = sandbox.fx(&["go", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(estimate_lines(&sandbox).is_empty());
    let proposed: Vec<Value> = sandbox
        .events()
        .into_iter()
        .filter(|e| e["type"] == "proposed")
        .collect();
    assert_eq!(proposed[0]["estimate"]["kind"], "unavailable");
}

#[test]
fn records_the_base_commit_and_the_fx_build() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    let base = git(&sandbox.repo, &["rev-parse", "main"]);
    let out = sandbox.fx(&["go", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    let events = sandbox.events();
    let started = events.iter().find(|e| e["type"] == "started").unwrap();
    assert_eq!(started["base"], "main");
    assert_eq!(started["base_sha"], base);
    let ended: Vec<&str> = events
        .iter()
        .filter(|e| e["type"] == "attempt_ended")
        .map(|e| e["fx"].as_str().unwrap())
        .collect();
    let costs = std::fs::read_to_string(sandbox.home.join("costs.jsonl")).unwrap();
    let ledger: Vec<Value> = costs
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert!(!ended[0].is_empty());
    assert_eq!(ledger.len(), ended.len());
    for (line, fx) in ledger.iter().zip(&ended) {
        assert_eq!(line["fx"], *fx);
    }
}

#[test]
fn skip_approval_carries_a_change_through_to_the_merge_prompt() {
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["go", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        types(&sandbox),
        [
            "triaged",
            "started",
            "proposed",
            "pull_opened",
            "approved",
            "checked",
            "judged",
            "messaged"
        ]
    );
    let labels = sandbox.labels(12);
    assert!(labels.contains(&"fx: ready to merge".into()), "{labels:?}");
    assert!(text(&sandbox.fx(&["issues"])).contains("needs you · fx merge 12"));
}

#[test]
fn skip_approval_approves_a_change_waiting_for_approval_and_carries_on() {
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    sandbox.fx(&["go", "12"]);
    let out = sandbox.fx(&["go", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    let approved: Vec<Value> = sandbox
        .events()
        .into_iter()
        .filter(|e| e["type"] == "approved")
        .collect();
    assert_eq!(approved.len(), 1);
    assert_eq!(approved[0]["automatic"], true);
    assert!(
        sandbox.labels(12).contains(&"fx: ready to merge".into()),
        "{:?}",
        sandbox.labels(12)
    );
}

#[test]
fn yolo_refuses_when_the_issue_already_has_a_change() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    sandbox.fx(&["go", "12"]);
    let out = sandbox.fx(&["go", "12", "--yolo"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("run `fx go 12`"), "{}", text(&out));
}

#[test]
fn shape_and_build_are_no_longer_commands() {
    let sandbox = sandbox(json!([]));
    for old in ["shape", "build"] {
        let out = sandbox.fx(&[old, "12"]);
        assert!(!out.status.success(), "{old}");
        assert!(
            text(&out).contains("unrecognized subcommand"),
            "{}",
            text(&out)
        );
    }
}

#[test]
fn a_finding_is_fixed_and_checked_again() {
    let finding = json!([{ "file": "src/send.js", "problem": "no test", "fix": "add one" }]);
    let fixer = json!({
        "when": "Resolve each finding",
        "writes": [{ "path": "test/send.test.js", "content": "ok\n" }],
        "commit": "test: cover send",
        "reply": report(json!({ "outcome": "done", "summary": "Added a test.",
            "resolutions": [{ "resolution": "fixed", "finding": 1 }] }))
    });
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(finding),
        fixer,
        scribe()
    ]));
    let out = sandbox.fx(&["go", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        types(&sandbox),
        [
            "triaged",
            "started",
            "proposed",
            "pull_opened",
            "approved",
            "checked",
            "judged",
            "checked",
            "messaged"
        ]
    );
}

#[test]
fn a_failing_check_gets_a_fix_before_review() {
    let broken = json!({
        "when": "You are factory's builder",
        "writes": [{ "path": "src/other.js", "content": "x\n" }],
        "reply": report(json!({ "outcome": "done", "summary": "Built." }))
    });
    let fix = json!({
        "when": "The `test` check fails",
        "writes": [{ "path": "src/send.js", "content": "ok\n" }],
        "reply": report(json!({ "outcome": "done", "summary": "Fixed." }))
    });
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        broken,
        fix,
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["go", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        types(&sandbox),
        [
            "triaged",
            "started",
            "proposed",
            "pull_opened",
            "approved",
            "checked",
            "checked",
            "judged",
            "messaged"
        ]
    );
    let checked: Vec<Value> = sandbox
        .events()
        .into_iter()
        .filter(|e| e["type"] == "checked")
        .collect();
    assert_eq!(checked[0]["failed"], "test");
    assert_eq!(checked[1]["failed"], Value::Null);
}

#[test]
fn dropping_without_a_terminal_says_to_pass_yes_and_changes_nothing() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    sandbox.fx(&["go", "12"]);
    let out = sandbox.fx(&["drop", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("fx drop 12 --yes"), "{}", text(&out));
    assert!(sandbox.home.join("test__app/worktrees/12").exists());
    assert!(!sandbox.home.join("test__app/locks/12").exists());
}

#[test]
fn drop_yes_drops_without_a_terminal() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    sandbox.fx(&["go", "12"]);
    let out = sandbox.fx(&["drop", "12", "--yes"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!sandbox.home.join("test__app/worktrees/12").exists());
    assert!(
        sandbox.labels(12).iter().all(|l| !l.starts_with("fx: ")),
        "{:?}",
        sandbox.labels(12)
    );
}

#[test]
fn approve_approves_a_proposal_without_a_terminal_and_carries_on() {
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["go", "12", "--approve"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("proposal:"), "{}", text(&out));
    let approved: Vec<Value> = sandbox
        .events()
        .into_iter()
        .filter(|e| e["type"] == "approved")
        .collect();
    assert_eq!(approved.len(), 1);
    assert_eq!(approved[0]["automatic"], false);
    assert!(sandbox.labels(12).contains(&"fx: ready to merge".into()));
    assert!(text(&out).contains("fx merge 12 --yes"), "{}", text(&out));
}

#[test]
fn approve_approves_a_change_already_waiting_for_approval() {
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let waiting = sandbox.fx(&["go", "12"]);
    assert!(
        text(&waiting).contains("fx go 12 --approve"),
        "{}",
        text(&waiting)
    );
    assert!(!sandbox.home.join("test__app/locks/12").exists());
    let out = sandbox.fx(&["go", "12", "--approve"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(sandbox.labels(12).contains(&"fx: ready to merge".into()));
}

#[test]
fn approve_has_no_effect_on_a_change_that_is_not_waiting() {
    let sandbox = proposed_change();
    let out = sandbox.fx(&["go", "12", "--approve"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        sandbox
            .events()
            .iter()
            .filter(|e| e["type"] == "approved")
            .count(),
        1
    );
    assert!(sandbox.labels(12).contains(&"fx: ready to merge".into()));
}

#[test]
fn approve_does_not_combine_with_skip_approval_or_yolo() {
    let sandbox = sandbox(json!([ready_bug()]));
    for other in ["--skip-approval", "--yolo"] {
        let out = sandbox.fx(&["go", "12", "--approve", other]);
        assert!(!out.status.success(), "{}", text(&out));
    }
}

// A change whose worktree was pruned: the log has its start, and the directory is gone.
fn pruned_change(sandbox: &Sandbox) {
    let started = "{\"at\":1,\"project\":\"test/app\",\"issue\":12,\"type\":\"started\",\"branch\":\"fx/12-x\",\"base\":\"main\",\"yolo\":false}\n";
    std::fs::write(sandbox.home.join("events.jsonl"), started).unwrap();
    assert!(!sandbox.home.join("test__app/worktrees/12").exists());
}

fn delete_issue(sandbox: &Sandbox, number: u64) {
    let mut store: Value =
        serde_json::from_str(&std::fs::read_to_string(&sandbox.store).unwrap()).unwrap();
    store["issues"]
        .as_array_mut()
        .unwrap()
        .retain(|i| i["number"] != number);
    std::fs::write(&sandbox.store, store.to_string()).unwrap();
}

#[test]
fn dropping_a_pruned_change_whose_issue_was_deleted_records_the_drop() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Reminders send twice", "labels": ["fx: building"] }
    ]));
    pruned_change(&sandbox);
    delete_issue(&sandbox, 12);
    let out = sandbox.fx_with(&["drop", "12"], &[("FACTORY_YES", "1")]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(types(&sandbox).last().unwrap(), "dropped");
}

#[test]
fn dropping_reports_a_label_error_that_is_not_a_deleted_issue() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Reminders send twice", "labels": ["fx: building"] }
    ]));
    pruned_change(&sandbox);
    let out = sandbox.fx_with(
        &["drop", "12"],
        &[("FACTORY_YES", "1"), ("FAKE_GH_DOWN", "1")],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("connection refused"), "{}", text(&out));
}

#[test]
fn closing_closes_the_issue_after_confirmation() {
    let sandbox = Sandbox::new(json!([
        { "number": 7, "title": "Old idea", "labels": ["fx: queued"] },
        { "number": 8, "title": "Keeper" }
    ]));
    let out = sandbox.fx(&["close", "7"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("terminal"));

    let out = sandbox.fx_typing(&["close", "8"], "n\n");
    assert!(out.status.success(), "{}", text(&out));
    assert_ne!(sandbox.issue(8)["state"], "closed");

    let out = sandbox.fx_typing(&["close", "7"], "y\n");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(sandbox.issue(7)["state"], "closed");
    assert!(sandbox.labels(7).is_empty(), "{:?}", sandbox.labels(7));
    let closed = sandbox.fx(&["issues", "--closed"]);
    assert!(text(&closed).contains("Old idea"), "{}", text(&closed));
}

#[test]
fn closing_refuses_while_a_change_is_live() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    sandbox.fx(&["go", "12"]);
    let out = sandbox.fx_typing(&["close", "12"], "y\n");
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("fx drop 12"), "{}", text(&out));
    assert_ne!(sandbox.issue(12)["state"], "closed");
}

fn fail_proposal(sandbox: &Sandbox) {
    let path = sandbox.home.join("events.jsonl");
    let mut events = std::fs::read_to_string(&path).unwrap();
    events.push_str("{\"at\":9,\"project\":\"test/app\",\"issue\":12,\"type\":\"failed\",\"reason\":\"still invalid\"}\n");
    std::fs::write(&path, events).unwrap();
}

#[test]
fn a_failed_change_asks_at_a_terminal_and_resuming_proposes_again_with_the_notes() {
    let sandbox = sandbox(json!([ready_bug(), proposer(), proposer()]));
    assert!(sandbox.fx(&["go", "12"]).status.success());
    fail_proposal(&sandbox);

    let out = sandbox.fx(&["go", "12"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("still invalid"), "{}", text(&out));
    assert!(sandbox.labels(12).contains(&"fx: failed".into()));
    let listing = text(&sandbox.fx(&["issues"]));
    assert!(listing.contains("failed · fx go 12"), "{listing}");

    let out = sandbox.fx_typing(&["go", "12"], "l\n");
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("still invalid"), "{}", text(&out));
    assert!(!types(&sandbox).contains(&"resumed".to_string()));

    let out = sandbox.fx_typing(&["go", "12"], "r\nkeep it small\n");
    assert!(out.status.success(), "{}", text(&out));
    let resumed: Vec<Value> = sandbox
        .events()
        .into_iter()
        .filter(|e| e["type"] == "resumed")
        .collect();
    assert_eq!(resumed[0]["notes"], "keep it small");
    let labels = sandbox.labels(12);
    assert!(
        labels.contains(&"fx: proposed".into()) && !labels.contains(&"fx: failed".into()),
        "{labels:?}"
    );
}

#[test]
fn yolo_builds_without_triage_or_a_proposal() {
    let sandbox = sandbox(json!([builder(), reviewer(json!([])), scribe()]));
    let out = sandbox.fx(&["go", "12", "--yolo"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        types(&sandbox),
        ["started", "checked", "judged", "messaged"]
    );
}

fn proposed_change() -> Sandbox {
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["go", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    sandbox
}

fn merge(sandbox: &Sandbox, env: &[(&str, &str)]) -> std::process::Output {
    let mut env = env.to_vec();
    env.push(("FACTORY_YES", "1"));
    sandbox.fx_with(&["merge", "12"], &env)
}

fn pulls(sandbox: &Sandbox) -> Vec<Value> {
    let store: Value =
        serde_json::from_str(&std::fs::read_to_string(&sandbox.store).unwrap()).unwrap();
    store["pulls"].as_array().cloned().unwrap_or_default()
}

fn calls(sandbox: &Sandbox, verb: &str) -> usize {
    std::fs::read_to_string(sandbox.store.with_extension("calls"))
        .unwrap()
        .lines()
        .filter(|l| l.starts_with(verb))
        .count()
}

#[test]
fn merging_opens_and_merges_a_pull_request_and_catches_the_checkout_up() {
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx_with(&["go", "12", "--skip-approval"], &[("FACTORY_YES", "1")]);
    assert!(out.status.success(), "{}", text(&out));
    let origin = sandbox.origin();
    assert_eq!(
        git(&origin, &["log", "--format=%s", "-2", "main"]),
        "fix(delivery): send each reminder once\nchore: start"
    );
    let body = git(&origin, &["log", "-1", "--format=%b", "main"]);
    assert!(body.ends_with("Fixes #12"), "{body}");
    assert_eq!(calls(&sandbox, "pr create"), 1);
    assert_eq!(calls(&sandbox, "pr ready"), 1);
    assert_eq!(calls(&sandbox, "pr merge"), 1);
    assert_eq!(pulls(&sandbox)[0]["isDraft"], false);
    assert!(
        sandbox.repo.join("src/send.js").exists(),
        "the checkout was fast-forwarded"
    );
    assert_eq!(
        git(&sandbox.repo, &["rev-parse", "main"]),
        git(&origin, &["rev-parse", "main"])
    );
    let archived = git(&sandbox.repo, &["ls-files", "openspec"]);
    assert!(
        archived.contains("archive/") && archived.contains("send-once"),
        "{archived}"
    );
    assert!(!sandbox.home.join("test__app/worktrees/12").exists());
    assert!(
        git(&origin, &["branch", "--format=%(refname:short)"]) == "main",
        "the pushed branch is deleted"
    );
    assert_eq!(sandbox.labels(12), ["bug", "fx: merged"]);
    assert!(text(&sandbox.fx(&["merge", "12"])).contains("no change to merge"));
}

#[test]
fn merging_with_the_checkout_elsewhere_moves_only_the_branch() {
    let sandbox = proposed_change();
    git(&sandbox.repo, &["checkout", "-q", "-b", "elsewhere"]);
    let out = merge(&sandbox, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!sandbox.repo.join("src/send.js").exists());
    assert_eq!(
        git(&sandbox.repo, &["log", "-1", "--format=%s", "main"]),
        "fix(delivery): send each reminder once"
    );
}

#[test]
fn merging_acts_on_the_open_pull_request_when_an_older_one_was_closed() {
    let sandbox = proposed_change();
    let mut store: Value =
        serde_json::from_str(&std::fs::read_to_string(&sandbox.store).unwrap()).unwrap();
    let mut open = store["pulls"][0].clone();
    store["pulls"][0]["state"] = json!("CLOSED");
    open["number"] = json!(2);
    open["url"] = json!("https://github.com/test/app/pull/2");
    store["pulls"].as_array_mut().unwrap().push(open);
    std::fs::write(&sandbox.store, store.to_string()).unwrap();
    let out = merge(&sandbox, &[]);
    assert!(out.status.success(), "{}", text(&out));
    let pulls = pulls(&sandbox);
    assert_eq!(pulls[0]["state"], "CLOSED");
    assert_eq!(pulls[1]["state"], "MERGED");
}

#[test]
fn a_refused_merge_leaves_the_change_ready_and_a_rerun_merges_it() {
    let sandbox = proposed_change();
    let out = merge(&sandbox, &[("FAKE_GH_REFUSE_MERGE", "1")]);
    let said = text(&out);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(
        said.contains("pull/1") && said.contains("run `fx merge 12`"),
        "{said}"
    );
    assert!(!types(&sandbox).contains(&"merged".to_string()));
    assert!(sandbox.labels(12).contains(&"fx: ready to merge".into()));
    let out = merge(&sandbox, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        calls(&sandbox, "pr create"),
        1,
        "the open pull request is reused"
    );
    assert_eq!(sandbox.labels(12), ["bug", "fx: merged"]);
}

#[test]
fn an_interrupted_merge_is_carried_on_without_the_prompt_and_logged_once() {
    let sandbox = proposed_change();
    let out = merge(&sandbox, &[("FAKE_GH_REFUSE_MERGE", "1")]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let types = types(&sandbox);
    assert_eq!(types.iter().filter(|t| *t == "merge_started").count(), 1);
    assert!(!types.contains(&"merged".to_string()));
    let out = sandbox.fx(&["merge", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("Merge?"), "{}", text(&out));
    let types = self::types(&sandbox);
    assert_eq!(types.iter().filter(|t| *t == "merge_started").count(), 1);
    assert_eq!(types.last().map(String::as_str), Some("merged"));
}

#[test]
fn a_transient_refusal_is_retried_and_the_change_merges() {
    let sandbox = proposed_change();
    let out = merge(
        &sandbox,
        &[
            ("FAKE_GH_FLAKY_MERGE", "1"),
            ("FX_MERGE_RETRY_WAIT_MS", "0"),
        ],
    );
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr merge"), 2);
    assert!(types(&sandbox).contains(&"merged".to_string()));
    assert_eq!(sandbox.labels(12), ["bug", "fx: merged"]);
}

#[test]
fn a_refusal_that_persists_on_a_clean_pull_request_ends_after_the_backoff_and_a_rerun_merges() {
    let sandbox = proposed_change();
    let out = merge(
        &sandbox,
        &[
            ("FAKE_GH_STUCK_MERGE", "1"),
            ("FX_MERGE_RETRY_WAIT_MS", "0"),
        ],
    );
    let said = text(&out);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("is not mergeable"), "{said}");
    assert!(said.contains("mergeStateStatus CLEAN"), "{said}");
    assert_eq!(calls(&sandbox, "pr merge"), 6);
    assert!(!types(&sandbox).contains(&"merged".to_string()));
    assert!(sandbox.labels(12).contains(&"fx: ready to merge".into()));
    let out = merge(&sandbox, &[]);
    assert!(out.status.success(), "{}", text(&out));
}

const BASE_MOVED: &str =
    "GraphQL: Base branch was modified. Review and try the merge again. (mergePullRequest)";

fn refused_merge(
    sandbox: &Sandbox,
    states: &str,
    error: &str,
    flaky: &str,
) -> std::process::Output {
    merge(
        sandbox,
        &[
            ("FAKE_GH_FLAKY_MERGE", flaky),
            ("FAKE_GH_MERGE_ERROR", error),
            ("FAKE_GH_STATES", states),
            ("FX_MERGE_RETRY_WAIT_MS", "0"),
        ],
    )
}

#[test]
fn a_refusal_while_github_is_still_checking_merges_whatever_its_wording() {
    let sandbox = proposed_change();
    let out = refused_merge(&sandbox, "UNKNOWN,CLEAN", BASE_MOVED, "1");
    let said = text(&out);
    assert!(out.status.success(), "{said}");
    assert!(!said.contains("Base branch was modified"), "{said}");
    assert!(
        said.contains("waiting for GitHub to finish checking #1"),
        "{said}"
    );
    assert_eq!(calls(&sandbox, "pr merge"), 2);
    assert!(types(&sandbox).contains(&"merged".to_string()));
}

#[test]
fn a_permanent_graphql_error_on_a_clean_pull_request_is_not_retried() {
    for error in [
        "GraphQL: Resource not accessible by integration (mergePullRequest)",
        "GraphQL: Could not resolve to a PullRequest with the number of 1. (repository.pullRequest)",
    ] {
        let sandbox = proposed_change();
        let out = refused_merge(&sandbox, "CLEAN", error, "9");
        let said = text(&out);
        assert_eq!(out.status.code(), Some(1), "{said}");
        assert!(said.contains(error), "{said}");
        assert_eq!(calls(&sandbox, "pr merge"), 1);
    }
}

#[test]
fn a_refusal_while_the_pull_request_is_a_draft_is_retried_until_it_merges() {
    let sandbox = proposed_change();
    let out = refused_merge(&sandbox, "DRAFT,CLEAN", BASE_MOVED, "1");
    let said = text(&out);
    assert!(out.status.success(), "{said}");
    assert!(!said.contains("Base branch was modified"), "{said}");
    assert_eq!(calls(&sandbox, "pr merge"), 2);
    assert!(types(&sandbox).contains(&"merged".to_string()));
}

#[test]
fn a_refusal_that_never_settles_names_the_status_it_was_last_read_with() {
    let sandbox = proposed_change();
    let out = refused_merge(&sandbox, "DRAFT", BASE_MOVED, "9");
    let said = text(&out);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("mergeStateStatus DRAFT"), "{said}");
    assert_eq!(calls(&sandbox, "pr merge"), 6);
    assert!(!types(&sandbox).contains(&"merged".to_string()));
}

#[test]
fn a_blocked_pull_request_is_not_retried_and_says_what_it_needs() {
    let sandbox = proposed_change();
    let out = refused_merge(&sandbox, "BLOCKED", BASE_MOVED, "9");
    let said = text(&out);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("reviews or required checks"), "{said}");
    assert_eq!(calls(&sandbox, "pr merge"), 1);
}

#[test]
fn a_pull_request_behind_its_base_goes_back_through_the_landing_once() {
    let sandbox = proposed_change();
    let out = refused_merge(&sandbox, "BEHIND,CLEAN", BASE_MOVED, "1");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr merge"), 2);
    assert_eq!(calls(&sandbox, "pr create"), 1);
    let types = types(&sandbox);
    assert_eq!(types.iter().filter(|t| *t == "merge_started").count(), 1);
    assert!(types.contains(&"merged".to_string()));
}

#[test]
fn a_pull_request_still_behind_after_the_second_try_stops() {
    let sandbox = proposed_change();
    let out = refused_merge(&sandbox, "BEHIND", BASE_MOVED, "9");
    let said = text(&out);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("second try"), "{said}");
    assert_eq!(calls(&sandbox, "pr merge"), 2);
    assert!(!types(&sandbox).contains(&"merged".to_string()));
}

#[test]
fn a_conflicting_pull_request_goes_back_through_the_landing_once() {
    let sandbox = proposed_change();
    let out = refused_merge(&sandbox, "DIRTY", BASE_MOVED, "9");
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr merge"), 2);
}

#[test]
fn a_network_error_is_retried() {
    let sandbox = proposed_change();
    let out = refused_merge(
        &sandbox,
        "",
        "Post \"https://api.github.com/graphql\": net/http: request canceled (timeout)",
        "2",
    );
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr merge"), 3);
}

#[test]
fn an_authentication_error_is_not_retried() {
    let sandbox = proposed_change();
    let out = refused_merge(
        &sandbox,
        "",
        "To get started with GitHub CLI, please run:  gh auth login",
        "9",
    );
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr merge"), 1);
}

#[test]
fn a_refusal_a_retry_cannot_fix_is_not_retried() {
    let sandbox = proposed_change();
    let out = merge(
        &sandbox,
        &[
            ("FAKE_GH_REFUSE_MERGE", "1"),
            ("FX_MERGE_RETRY_WAIT_MS", "0"),
        ],
    );
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr merge"), 1);
}

#[test]
fn a_pull_request_that_stays_open_is_not_recorded_as_merged() {
    let sandbox = proposed_change();
    let out = merge(&sandbox, &[("FAKE_GH_LEAVE_OPEN", "1")]);
    let said = text(&out);
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("pull/1") && said.contains("not merged"),
        "{said}"
    );
    assert!(!types(&sandbox).contains(&"merged".to_string()));
    assert!(!sandbox.labels(12).contains(&"fx: merged".into()));
}

#[test]
fn a_pull_request_merged_meanwhile_is_recorded_without_opening_another() {
    let sandbox = proposed_change();
    merge(&sandbox, &[("FAKE_GH_LEAVE_OPEN", "1")]);
    let store: Value =
        serde_json::from_str(&std::fs::read_to_string(&sandbox.store).unwrap()).unwrap();
    let branch = store["pulls"][0]["head"].as_str().unwrap().to_string();
    let tree = git(&sandbox.repo, &["rev-parse", &format!("{branch}^{{tree}}")]);
    let tip = git(&sandbox.origin(), &["rev-parse", "main"]);
    let commit = git(
        &sandbox.origin(),
        &["commit-tree", &tree, "-p", &tip, "-m", "merged on GitHub"],
    );
    git(
        &sandbox.origin(),
        &["update-ref", "refs/heads/main", &commit],
    );
    let mut store = store;
    store["pulls"][0]["state"] = json!("MERGED");
    store["pulls"][0]["mergeCommit"] = json!({ "oid": commit });
    std::fs::write(&sandbox.store, store.to_string()).unwrap();
    let out = merge(&sandbox, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr create"), 1);
    assert_eq!(calls(&sandbox, "pr merge"), 1);
    let merged: Vec<Value> = sandbox
        .events()
        .into_iter()
        .filter(|e| e["type"] == "merged")
        .collect();
    assert_eq!(merged[0]["commit"], commit);
    assert_eq!(sandbox.labels(12), ["bug", "fx: merged"]);
}

#[test]
fn a_gh_that_is_signed_out_says_how_to_sign_in_and_to_run_again() {
    let sandbox = proposed_change();
    let out = merge(&sandbox, &[("FAKE_GH_PR_FAILS", "1")]);
    let said = text(&out);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(
        said.contains("gh auth login") && said.contains("fx merge 12"),
        "{said}"
    );
    assert!(sandbox.labels(12).contains(&"fx: ready to merge".into()));
}

#[test]
fn a_stuck_scribe_falls_back_to_the_title_rather_than_failing() {
    let stuck = json!({ "when": "You are factory's scribe", "reply": "No idea." });
    let sandbox = sandbox(json!([builder(), reviewer(json!([])), stuck]));
    let out = sandbox.fx(&["go", "12", "--yolo"]);
    assert!(out.status.success(), "{}", text(&out));
    let messaged: Vec<Value> = sandbox
        .events()
        .into_iter()
        .filter(|e| e["type"] == "messaged")
        .collect();
    assert_eq!(messaged[0]["message"], "chore: reminders send twice");
}

#[test]
fn a_commit_that_lands_on_the_base_before_the_merge_survives_it() {
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["go", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    std::fs::write(sandbox.repo.join("NOTES.md"), "mine\n").unwrap();
    git(&sandbox.repo, &["add", "NOTES.md"]);
    git(&sandbox.repo, &["commit", "-q", "-m", "docs: my notes"]);
    git(&sandbox.repo, &["push", "-q", "origin", "main"]);
    let out = merge(&sandbox, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        git(&sandbox.origin(), &["log", "--format=%s", "-3", "main"]),
        "fix(delivery): send each reminder once\ndocs: my notes\nchore: start"
    );
    assert!(sandbox.repo.join("NOTES.md").exists() && sandbox.repo.join("src/send.js").exists());
}

#[test]
fn a_dependency_file_holds_human_at_merge_whatever_the_reviewer_says() {
    let manifest = json!({
        "when": "You are factory's builder",
        "writes": [
            { "path": "src/send.js", "content": "export const send = () => 1;\n" },
            { "path": "Cargo.toml", "content": "[package]\nname = \"x\"\n" }
        ],
        "commit": "chore: add a manifest",
        "reply": report(json!({ "outcome": "done", "summary": "Added." }))
    });
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        manifest,
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["go", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    let events = sandbox.events();
    let judged = events.iter().find(|e| e["type"] == "judged").unwrap();
    assert_eq!(judged["human"], "merge");
    assert_eq!(judged["floors"], json!(["Cargo.toml"]));
    let comments = sandbox.issue(12)["comments"].to_string();
    assert!(comments.contains("human: merge"), "{comments}");
}

#[test]
fn a_revision_at_the_merge_stop_is_reviewed_and_messaged_again() {
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["go", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = sandbox.fx_typing(&["merge", "12"], "r\nrename it\n");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        types(&sandbox),
        [
            "triaged",
            "started",
            "proposed",
            "pull_opened",
            "approved",
            "checked",
            "judged",
            "messaged",
            "revised",
            "checked",
            "judged",
            "messaged"
        ]
    );
}

#[test]
fn the_draft_follows_each_step_and_the_merge_prompt_links_to_it() {
    let sandbox = proposed_change();
    let branch = "fx/12-reminders-send-twice";
    let worktree = sandbox.home.join("test__app/worktrees/12");
    assert_eq!(
        git(&sandbox.origin(), &["rev-parse", branch]),
        git(&worktree, &["rev-parse", "HEAD"])
    );
    assert_eq!(pulls(&sandbox)[0]["isDraft"], false);
    let out = merge(&sandbox, &[]);
    assert!(
        text(&out).contains("pull request: https://github.com/test/app/pull/1"),
        "{}",
        text(&out)
    );
}

#[test]
fn the_pull_request_stays_a_draft_until_the_change_reaches_merge() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    let out = sandbox.fx_typing(&["go", "12"], "l\n");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(pulls(&sandbox)[0]["isDraft"], true);
    assert_eq!(calls(&sandbox, "pr ready"), 0);
}

#[test]
fn the_pull_request_is_ready_when_merge_is_asked_and_yes_only_merges_it() {
    let sandbox = proposed_change();
    assert_eq!(pulls(&sandbox)[0]["isDraft"], false);
    assert_eq!(calls(&sandbox, "pr ready"), 1);
    assert!(sandbox.labels(12).contains(&"fx: ready to merge".into()));
    let out = merge(&sandbox, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr ready"), 1);
    assert_eq!(calls(&sandbox, "pr merge"), 1);
}

#[test]
fn a_draft_at_merge_is_marked_ready_before_it_is_merged() {
    let sandbox = proposed_change();
    let store: Value =
        serde_json::from_str(&std::fs::read_to_string(&sandbox.store).unwrap()).unwrap();
    let mut store = store;
    store["pulls"][0]["isDraft"] = json!(true);
    std::fs::write(&sandbox.store, store.to_string()).unwrap();
    let out = merge(&sandbox, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr ready"), 2);
    assert_eq!(calls(&sandbox, "pr merge"), 1);
}

#[test]
fn revising_at_merge_makes_the_pull_request_a_draft_until_it_reaches_merge_again() {
    let again = json!({
        "when": "You are factory's builder",
        "writes": [{ "path": "src/blue.js", "content": "export const blue = 1;\n" }],
        "commit": "fix: make it blue",
        "reply": report(json!({ "outcome": "done", "summary": "Blue." }))
    });
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe(),
        again,
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["go", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = sandbox.fx_typing(&["merge", "12"], "r\nmake it blue\nl\n");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr ready"), 3, "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr ready 1 --repo test/app --undo"), 1);
    assert_eq!(pulls(&sandbox)[0]["isDraft"], false);
    assert_eq!(calls(&sandbox, "pr merge"), 0);
}

#[test]
fn the_leads_question_is_preceded_by_the_pull_request_link() {
    let stuck = json!({
        "when": "You are factory's builder",
        "reply": report(json!({ "outcome": "stuck", "summary": "Cannot tell which." }))
    });
    let lead = json!({
        "when": "You are factory's lead",
        "reply": report(json!({
            "tool": "ask_you",
            "question": { "question": "Which page?", "options": ["login", "home"], "recommended": "login" }
        }))
    });
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        stuck,
        lead,
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx_with(&["go", "12", "--skip-approval"], &[("FACTORY_YES", "1")]);
    let shown = text(&out);
    let (before, _) = shown.split_once("\nWhich page?\n").expect(&shown);
    assert!(
        before
            .trim_end()
            .ends_with("pull request: https://github.com/test/app/pull/1"),
        "{shown}"
    );
}

#[test]
fn a_draft_that_cannot_be_opened_does_not_stop_the_change_and_the_merge_opens_the_pull_request() {
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx_with(
        &["go", "12", "--skip-approval"],
        &[("FAKE_GH_PR_FAILS", "1")],
    );
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("not up to date"), "{}", text(&out));
    assert!(!types(&sandbox).contains(&"pull_opened".to_string()));
    let out = merge(&sandbox, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr ready"), 0);
    assert!(types(&sandbox).contains(&"pull_opened".to_string()));
    assert_eq!(sandbox.labels(12), ["bug", "fx: merged"]);
}

#[test]
fn choosing_open_at_merge_opens_the_pull_request_and_asks_again_without_a_state_change() {
    let sandbox = proposed_change();
    let before = types(&sandbox);
    let out = sandbox.fx_typing(&["merge", "12"], "o\nl\n");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(text(&out).matches("Merge?").count(), 2, "{}", text(&out));
    assert_eq!(
        calls(
            &sandbox,
            "pr view https://github.com/test/app/pull/1 --repo test/app --web"
        ),
        1
    );
    assert_eq!(types(&sandbox), before);
}

#[test]
fn choosing_open_at_approve_opens_the_pull_request_and_asks_again_without_a_state_change() {
    let baseline = sandbox(json!([ready_bug(), proposer()]));
    let out = baseline.fx_typing(&["go", "12"], "l\n");
    assert!(out.status.success(), "{}", text(&out));
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    let out = sandbox.fx_typing(&["go", "12"], "o\nl\n");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(text(&out).matches("Approve?").count(), 2, "{}", text(&out));
    assert_eq!(
        calls(
            &sandbox,
            "pr view https://github.com/test/app/pull/1 --repo test/app --web"
        ),
        1
    );
    assert_eq!(types(&sandbox), types(&baseline));
}

#[test]
fn a_pull_request_that_cannot_be_opened_is_reported_and_the_question_is_asked_again() {
    let sandbox = proposed_change();
    let out = sandbox.fx_typing_with(&["merge", "12"], "o\nl\n", &[("FAKE_GH_PR_FAILS", "1")]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("could not open the pull request"),
        "{}",
        text(&out)
    );
    assert_eq!(text(&out).matches("Merge?").count(), 2, "{}", text(&out));
}

#[test]
fn approve_lists_open_second_when_the_change_has_a_pull_request() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    let out = sandbox.fx_typing(&["go", "12"], "l\n");
    assert!(
        text(&out).contains("Approve? [y]es / [o]pen / [r]evise / [d]rop / [l]ater"),
        "{}",
        text(&out)
    );
}

#[test]
fn go_on_lists_open_second_when_the_change_has_a_pull_request() {
    let sandbox = sandbox(json!([ready_bug(), proposer(), builder()]));
    sandbox.settings(json!({
        "checkpoints": "after build",
        "checks": { "test": "test -f src/send.js" }
    }));
    let out = sandbox.fx_typing(&["go", "12", "--skip-approval"], "l\n");
    assert!(
        text(&out).contains("Go on? [y]es / [o]pen / [r]evise / [l]ater"),
        "{}",
        text(&out)
    );
}

#[test]
fn a_confirmation_without_a_pull_request_does_not_offer_open() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    let out = sandbox.fx_typing_with(&["go", "12"], "l\n", &[("FAKE_GH_PR_FAILS", "1")]);
    assert!(
        text(&out).contains("Approve? [y]es / [r]evise / [d]rop / [l]ater"),
        "{}",
        text(&out)
    );
}

#[test]
fn diff_shows_the_commits_and_edits_of_a_change_piped_plain() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    let out = sandbox.fx(&["go", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    let worktree = sandbox.home.join("test__app/worktrees/12");
    std::fs::write(worktree.join("NOTES.md"), "committed\n").unwrap();
    git(&worktree, &["add", "NOTES.md"]);
    git(&worktree, &["commit", "-q", "-m", "docs: notes"]);
    std::fs::write(
        worktree.join("openspec/changes/send-once/tasks.md"),
        "## 1. Send once\n\n- [x] 1.1 Claim before sending\n",
    )
    .unwrap();
    let out = sandbox.fx(&["diff", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    let shown = text(&out);
    assert!(shown.contains("+++ b/NOTES.md"), "{shown}");
    assert!(
        shown.contains("+++ b/openspec/changes/send-once/tasks.md"),
        "{shown}"
    );
    assert!(!shown.contains('\u{1b}'), "{shown:?}");
}

#[test]
fn diff_needs_a_live_change() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    let out = sandbox.fx(&["diff", "12"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out).contains("#12 has no change to diff"),
        "{}",
        text(&out)
    );
}

#[test]
fn path_prints_the_worktree_of_a_live_change_and_nothing_else() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    let out = sandbox.fx(&["go", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    let worktree = sandbox.home.join("test__app/worktrees/12");
    let out = sandbox.fx(&["path", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{}\n", worktree.display())
    );
}

#[test]
fn path_needs_a_live_change() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    let out = sandbox.fx(&["path", "12"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "{}", text(&out));
    assert!(text(&out).contains("#12 has no change"), "{}", text(&out));
}

#[test]
fn path_needs_the_worktree_to_exist() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    let out = sandbox.fx(&["go", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    std::fs::remove_dir_all(sandbox.home.join("test__app/worktrees/12")).unwrap();
    let out = sandbox.fx(&["path", "12"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "{}", text(&out));
    assert!(
        text(&out).contains("#12's worktree is missing"),
        "{}",
        text(&out)
    );
}

#[test]
fn a_builder_that_finishes_a_conflicted_rebase_sends_the_change_back_to_be_checked() {
    let resolver = json!({
        "when": "stopped on conflicts",
        "writes": [{ "path": "src/send.js", "content": "export const send = () => 3;\n" }],
        "run": [["git", "add", "-A"], ["git", "rebase", "--continue"]],
        "reply": report(json!({ "outcome": "done", "summary": "Resolved the conflict." }))
    });
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe(),
        resolver,
        reviewer(json!([]))
    ]));
    let out = sandbox.fx(&["go", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    std::fs::create_dir_all(sandbox.repo.join("src")).unwrap();
    std::fs::write(
        sandbox.repo.join("src/send.js"),
        "export const send = () => 2;\n",
    )
    .unwrap();
    git(&sandbox.repo, &["add", "-A"]);
    git(&sandbox.repo, &["commit", "-q", "-m", "feat: send other"]);
    git(&sandbox.repo, &["push", "-q", "origin", "main"]);
    let out = merge(&sandbox, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("by hand"), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr merge"), 1);
    assert_eq!(sandbox.labels(12), ["bug", "fx: merged"]);
}

#[test]
fn go_refuses_a_parent_and_names_its_open_sub_issues() {
    let sandbox = Sandbox::new(json!([
        { "number": 145, "title": "Explore", "labels": ["fx: parent"], "sub_issues": [146, 147, 148] },
        { "number": 146, "title": "One" },
        { "number": 147, "title": "Two" },
        { "number": 148, "title": "Done", "state": "closed" },
    ]));
    sandbox.script(json!([]));
    let out = sandbox.fx(&["go", "145"]);
    assert!(!out.status.success());
    assert!(text(&out).contains("`fx go 146 147`"), "{}", text(&out));
    let out = sandbox.fx(&["go", "146", "145"]);
    assert!(!out.status.success());
    assert!(text(&out).contains("`fx go 146 147`"), "{}", text(&out));
    assert!(sandbox.events().is_empty());
}

#[test]
fn an_issue_with_open_sub_issues_is_not_proposed_with_or_without_the_label() {
    for labels in [json!([]), json!(["fx: ready"])] {
        let sandbox = Sandbox::new(json!([
            { "number": 12, "title": "Big", "labels": labels, "sub_issues": [13] },
            { "number": 13, "title": "Part" },
        ]));
        sandbox.script(json!([ready_bug(), proposer()]));
        let out = sandbox.fx(&["go", "12"]);
        assert!(!out.status.success(), "{}", text(&out));
        assert!(text(&out).contains("#12 is a parent"), "{}", text(&out));
        assert!(!sandbox.labels(12).contains(&"fx: proposing".into()));
        assert!(sandbox.events().iter().all(|e| e["stage"] != "propose"));
    }
}

#[test]
fn merging_without_a_terminal_and_without_yes_says_how_to_answer_and_holds_no_lock() {
    let sandbox = proposed_change();
    let out = sandbox.fx(&["merge", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("fx merge 12 --yes"), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr merge"), 0);
    assert!(!sandbox.home.join("test__app/locks/12").exists());
}

#[test]
fn merge_yes_merges_without_a_terminal() {
    let sandbox = proposed_change();
    let out = sandbox.fx(&["merge", "12", "--yes"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(calls(&sandbox, "pr merge"), 1);
    assert!(sandbox.events().iter().any(|e| e["type"] == "merged"));
}

fn attempt_heads(sandbox: &Sandbox) -> Vec<(u64, String)> {
    sandbox
        .events()
        .iter()
        .filter(|e| e["type"] == "attempt_ended")
        .filter_map(|e| Some((e["attempt"].as_u64()?, e["head"].as_str()?.to_string())))
        .collect()
}

#[test]
fn each_committing_attempt_records_its_head_and_a_ref_that_outlives_a_merge() {
    let sandbox = sandbox(json!([
        ready_bug(),
        proposer(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx_with(&["go", "12", "--skip-approval"], &[("FACTORY_YES", "1")]);
    assert!(out.status.success(), "{}", text(&out));
    let heads = attempt_heads(&sandbox);
    assert_eq!(heads.len(), 2, "{heads:?}");
    for (attempt, head) in &heads {
        assert_eq!(
            git(
                &sandbox.repo,
                &["rev-parse", &format!("refs/fx/12/{attempt}")]
            ),
            *head
        );
    }
    let base = sandbox
        .events()
        .iter()
        .find(|e| e["type"] == "started")
        .unwrap()["base_sha"]
        .as_str()
        .unwrap()
        .to_string();
    let diff = git(&sandbox.repo, &["diff", "--name-only", &base, &heads[1].1]);
    assert!(diff.contains("src/send.js"), "{diff}");
    let costs = std::fs::read_to_string(sandbox.home.join("costs.jsonl")).unwrap();
    assert!(!costs.contains("head"), "{costs}");
}

#[test]
fn a_dropped_change_keeps_its_attempt_refs() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    sandbox.fx(&["go", "12"]);
    let heads = attempt_heads(&sandbox);
    assert_eq!(heads.len(), 1, "{heads:?}");
    let out = sandbox.fx(&["drop", "12", "--yes"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        git(&sandbox.repo, &["rev-parse", "refs/fx/12/2"]),
        heads[0].1
    );
}

#[test]
fn keep_attempts_off_records_no_head_and_makes_no_ref() {
    let sandbox = sandbox(json!([ready_bug(), proposer()]));
    sandbox.settings(json!({ "keepAttempts": false }));
    let out = sandbox.fx(&["go", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(attempt_heads(&sandbox).is_empty());
    assert_eq!(git(&sandbox.repo, &["for-each-ref", "refs/fx"]), "");
}

#[test]
fn a_stuck_attempt_records_no_head() {
    let sandbox = sandbox(json!([
        ready_bug(),
        { "when": "You are factory's proposer", "reply": "no report" },
        { "when": "You are factory's proposer", "reply": "no report" }
    ]));
    sandbox.fx(&["go", "12"]);
    assert!(attempt_heads(&sandbox).is_empty());
    assert_eq!(git(&sandbox.repo, &["for-each-ref", "refs/fx"]), "");
}
