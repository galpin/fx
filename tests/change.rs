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
            "state": "ready", "kind": "bug", "summary": "A retry sends twice.",
            "body": "<!-- fx:issue v1 bug -->\n## Summary\nA retry sends twice."
        }))
    })
}

fn shaper() -> Value {
    json!({
        "when": "You are factory's shaper",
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
        "reply": report(json!({ "summary": "Looks right.", "findings": findings }))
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
fn shapes_then_waits_for_approval_without_a_terminal() {
    let sandbox = sandbox(json!([ready_bug(), shaper()]));
    let out = sandbox.fx(&["shape", "12"]);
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
        "docs(openspec): propose send-once"
    );
    assert_eq!(types(&sandbox), ["triaged", "started", "shaped"]);
}

#[test]
fn skip_approval_carries_a_change_through_to_the_merge_prompt() {
    let sandbox = sandbox(json!([
        ready_bug(),
        shaper(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["shape", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        types(&sandbox),
        [
            "triaged", "started", "shaped", "approved", "checked", "messaged"
        ]
    );
    let labels = sandbox.labels(12);
    assert!(labels.contains(&"fx: ready to merge".into()), "{labels:?}");
    assert!(text(&sandbox.fx(&["issues"])).contains("needs you · fx merge 12"));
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
        shaper(),
        builder(),
        reviewer(finding),
        fixer,
        scribe()
    ]));
    let out = sandbox.fx(&["shape", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        types(&sandbox),
        [
            "triaged", "started", "shaped", "approved", "checked", "checked", "messaged"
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
        shaper(),
        broken,
        fix,
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["shape", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        types(&sandbox),
        [
            "triaged", "started", "shaped", "approved", "checked", "checked", "messaged"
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
fn dropping_needs_a_terminal_and_build_needs_a_change() {
    let sandbox = sandbox(json!([ready_bug(), shaper()]));
    let out = sandbox.fx(&["build", "12"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("run `fx shape 12`"));
    sandbox.fx(&["shape", "12"]);
    let out = sandbox.fx(&["drop", "12"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("needs you at a terminal"));
    let out = sandbox.fx_with(&["drop", "12"], &[("FACTORY_YES", "1")]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!sandbox.home.join("test__app/worktrees/12").exists());
    assert!(
        sandbox.labels(12).iter().all(|l| !l.starts_with("fx: ")),
        "{:?}",
        sandbox.labels(12)
    );
}

#[test]
fn yolo_builds_without_triage_or_a_proposal() {
    let sandbox = sandbox(json!([builder(), reviewer(json!([])), scribe()]));
    let out = sandbox.fx(&["build", "12", "--yolo"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(types(&sandbox), ["started", "checked", "messaged"]);
}

#[test]
fn merging_lands_one_commit_and_fast_forwards_the_checkout() {
    let sandbox = sandbox(json!([
        ready_bug(),
        shaper(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx_with(&["shape", "12", "--skip-approval"], &[("FACTORY_YES", "1")]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        git(&sandbox.repo, &["log", "--format=%s", "-2"]),
        "fix(delivery): send each reminder once\nchore: start"
    );
    let body = git(&sandbox.repo, &["log", "-1", "--format=%b"]);
    assert!(body.ends_with("Fixes #12"), "{body}");
    assert!(
        sandbox.repo.join("src/send.js").exists(),
        "the checkout was fast-forwarded"
    );
    let archived = git(&sandbox.repo, &["ls-files", "openspec"]);
    assert!(
        archived.contains("archive/") && archived.contains("send-once"),
        "{archived}"
    );
    assert!(!sandbox.home.join("test__app/worktrees/12").exists());
    assert_eq!(sandbox.labels(12), ["bug", "fx: merged"]);
    assert!(text(&sandbox.fx(&["merge", "12"])).contains("no change to merge"));
}

#[test]
fn merging_with_the_checkout_elsewhere_moves_only_the_branch() {
    let sandbox = sandbox(json!([
        ready_bug(),
        shaper(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["shape", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    git(&sandbox.repo, &["checkout", "-q", "-b", "elsewhere"]);
    let out = sandbox.fx_with(&["merge", "12"], &[("FACTORY_YES", "1")]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!sandbox.repo.join("src/send.js").exists());
    assert_eq!(
        git(&sandbox.repo, &["log", "-1", "--format=%s", "main"]),
        "fix(delivery): send each reminder once"
    );
}

#[test]
fn a_stuck_scribe_falls_back_to_the_title_rather_than_failing() {
    let stuck = json!({ "when": "You are factory's scribe", "reply": "No idea." });
    let sandbox = sandbox(json!([builder(), reviewer(json!([])), stuck]));
    let out = sandbox.fx(&["build", "12", "--yolo"]);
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
        shaper(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["shape", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    std::fs::write(sandbox.repo.join("NOTES.md"), "mine\n").unwrap();
    git(&sandbox.repo, &["add", "NOTES.md"]);
    git(&sandbox.repo, &["commit", "-q", "-m", "docs: my notes"]);
    let out = sandbox.fx_with(&["merge", "12"], &[("FACTORY_YES", "1")]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        git(&sandbox.repo, &["log", "--format=%s", "-3"]),
        "fix(delivery): send each reminder once\ndocs: my notes\nchore: start"
    );
    assert!(sandbox.repo.join("NOTES.md").exists() && sandbox.repo.join("src/send.js").exists());
}

#[test]
fn a_revision_at_the_merge_stop_is_reviewed_and_messaged_again() {
    let sandbox = sandbox(json!([
        ready_bug(),
        shaper(),
        builder(),
        reviewer(json!([])),
        scribe(),
        builder(),
        reviewer(json!([])),
        scribe()
    ]));
    let out = sandbox.fx(&["shape", "12", "--skip-approval"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = sandbox.fx_typing(&["merge", "12"], "r\nrename it\n");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        types(&sandbox),
        [
            "triaged", "started", "shaped", "approved", "checked", "messaged", "revised",
            "checked", "messaged"
        ]
    );
}
