mod sandbox;

use sandbox::{Sandbox, text};
use serde_json::{Value, json};

fn report(verdict: Value) -> String {
    format!("I read it.\n```json\n{verdict}\n```\n")
}

#[test]
fn a_clear_bug_is_rewritten_labelled_and_commented() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Reminders send twice", "body": "after a retry it sends again" }
    ]));
    sandbox.script(json!([{
        "when": "Triage GitHub issue #12",
        "reply": report(json!({
            "state": "ready", "kind": "bug", "summary": "A retry sends the reminder again.",
            "notes": "deliver in src/send.js pushes twice",
            "body": "<!-- fx:issue v1 bug -->\n## Summary\nA retry sends the reminder again."
        }))
    }]));
    let out = sandbox.fx(&["triage", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("https://github.com/test/app/issues/12"),
        "{}",
        text(&out)
    );
    let issue = sandbox.issue(12);
    let body = issue["body"].as_str().unwrap();
    assert!(body.starts_with("<!-- fx:issue v1 bug -->"), "{body}");
    assert!(
        body.contains("Original issue</summary>\n\nafter a retry it sends again"),
        "{body}"
    );
    let labels = sandbox.labels(12);
    assert!(
        labels.contains(&"fx: ready".into()) && labels.contains(&"bug".into()),
        "{labels:?}"
    );
    let comment = issue["comments"][0].as_str().unwrap();
    assert!(
        comment.contains("**This issue is ready to shape.** Kind: bug"),
        "{comment}"
    );
    let events = sandbox.events();
    let types: Vec<&str> = events.iter().map(|e| e["type"].as_str().unwrap()).collect();
    assert_eq!(types, ["attempt_started", "attempt_ended", "triaged"]);
    let costs = std::fs::read_to_string(sandbox.home.join("costs.jsonl")).unwrap();
    assert!(
        costs.contains("\"role\":\"triager\"") && costs.contains("\"usd\":0.25"),
        "{costs}"
    );
    assert!(!text(&sandbox.fx(&["issues"])).contains("not triaged"));
}

#[test]
fn several_issues_are_each_triaged_in_one_command() {
    let sandbox = Sandbox::new(json!([
        { "number": 1, "title": "Typo", "body": "teh" },
        { "number": 2, "title": "Crash", "body": "it crashes" }
    ]));
    sandbox.script(json!([
        { "when": "Triage GitHub issue #1", "reply": report(json!({
            "state": "ready", "kind": "docs", "summary": "Fix a typo.",
            "body": "<!-- fx:issue v1 docs -->\n## Summary\nFix a typo."
        })) },
        { "when": "Triage GitHub issue #2", "reply": report(json!({
            "state": "ready", "kind": "bug", "summary": "It crashes.",
            "body": "<!-- fx:issue v1 bug -->\n## Summary\nIt crashes."
        })) }
    ]));
    let out = sandbox.fx(&["triage", "1", "2"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("https://github.com/test/app/issues/1"));
    assert!(text(&out).contains("https://github.com/test/app/issues/2"));
    for (number, label) in [(1, "documentation"), (2, "bug")] {
        let issue = sandbox.issue(number);
        assert!(
            issue["body"]
                .as_str()
                .unwrap()
                .starts_with("<!-- fx:issue v1 "),
            "{issue}"
        );
        let labels = sandbox.labels(number);
        assert!(
            labels.contains(&"fx: ready".into()) && labels.contains(&label.into()),
            "#{number} {labels:?}"
        );
        assert!(
            issue["comments"][0]
                .as_str()
                .unwrap()
                .contains("is ready to shape"),
            "{issue}"
        );
    }
}

#[test]
fn a_repeated_number_is_triaged_once() {
    let sandbox = Sandbox::new(json!([{ "number": 1, "title": "Typo", "body": "teh" }]));
    sandbox.script(json!([{
        "when": "Triage GitHub issue #1",
        "reply": report(json!({
            "state": "ready", "kind": "docs", "summary": "Fix a typo.",
            "body": "<!-- fx:issue v1 docs -->\n## Summary\nFix a typo."
        }))
    }]));
    let out = sandbox.fx(&["triage", "1", "1"]);
    assert!(out.status.success(), "{}", text(&out));
    let triaged = sandbox
        .events()
        .iter()
        .filter(|e| e["type"] == "triaged")
        .count();
    assert_eq!(triaged, 1);
}

#[test]
fn a_failing_issue_does_not_stop_the_rest() {
    let sandbox = Sandbox::new(json!([
        { "number": 1, "title": "Typo", "body": "teh" },
        { "number": 2, "title": "Crash", "body": "it crashes" }
    ]));
    std::fs::write(
        sandbox.home.join("events.jsonl"),
        r#"{"at":1,"project":"test/app","issue":1,"type":"started","branch":"fx/1-typo","base":"main","yolo":false}
"#,
    )
    .unwrap();
    sandbox.script(json!([{
        "when": "Triage GitHub issue #2",
        "reply": report(json!({
            "state": "ready", "kind": "bug", "summary": "It crashes.",
            "body": "<!-- fx:issue v1 bug -->\n## Summary\nIt crashes."
        }))
    }]));
    let out = sandbox.fx(&["triage", "1", "2"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("#1: #1 has a change in progress"),
        "{}",
        text(&out)
    );
    assert!(sandbox.labels(2).contains(&"fx: ready".into()));
    assert_eq!(sandbox.issue(1)["body"], "teh");
}

#[test]
fn a_bad_report_is_sent_back_once() {
    let sandbox = Sandbox::new(json!([{ "number": 3, "title": "Crash", "body": "it crashes" }]));
    let questions = json!([{ "question": "Which page?", "options": ["login", "home"], "recommended": "login" }]);
    sandbox.script(json!([
        { "when": "Triage GitHub issue #3", "reply": report(json!({ "state": "needs_info", "kind": "bug", "summary": "s" })) },
        { "when": "not accepted", "reply": report(json!({
            "state": "needs_info", "kind": "bug", "summary": "Which page crashes?",
            "questions": questions,
            "body": "<!-- fx:issue v1 bug -->\n## Summary\nA crash.\n\n## Steps to reproduce\nMissing: which page."
        })) }
    ]));
    let out = sandbox.fx(&["triage", "3"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("https://github.com/test/app/issues/3"));
    assert!(sandbox.labels(3).contains(&"fx: needs info".into()));
    let comment = sandbox.issue(3)["comments"][0]
        .as_str()
        .unwrap()
        .to_string();
    assert!(comment.contains("- login (recommended)"), "{comment}");
}

#[test]
fn a_stuck_triager_changes_nothing_on_github() {
    let sandbox = Sandbox::new(json!([{ "number": 4, "title": "Vague", "body": "fix it" }]));
    sandbox.script(json!([{ "when": "Triage GitHub issue #4", "reply": "I can't tell." }]));
    let out = sandbox.fx(&["triage", "4"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("got stuck"));
    let issue = sandbox.issue(4);
    assert_eq!(issue["body"], "fix it");
    assert!(sandbox.labels(4).is_empty());
}

#[test]
fn a_model_the_agent_lacks_falls_through_to_the_next() {
    let sandbox = Sandbox::new(json!([{ "number": 5, "title": "Typo", "body": "teh" }]));
    sandbox.script(json!([{
        "when": "Triage GitHub issue #5",
        "reply": report(json!({
            "state": "ready", "kind": "docs", "summary": "Fix a typo.",
            "body": "<!-- fx:issue v1 docs -->\n## Summary\nFix a typo."
        }))
    }]));
    sandbox.settings(json!({ "tiers": {
        "cheap": ["claude/haiku"], "standard": ["claude/nope", "claude/sonnet"], "strong": ["claude/opus"]
    } }));
    let out = sandbox.fx(&["triage", "5"]);
    assert!(out.status.success(), "{}", text(&out));
    let events = sandbox.events();
    let started: Vec<&Value> = events
        .iter()
        .filter(|e| e["type"] == "attempt_started")
        .collect();
    assert_eq!(started.len(), 1);
    assert_eq!(started[0]["model"], "claude/sonnet");
}
