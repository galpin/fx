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
            "state": "ready", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "A retry sends the reminder again.",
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
        comment.contains("**This issue is ready to propose.** Kind: bug"),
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
            "state": "ready", "kind": "docs", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "Fix a typo.",
            "body": "<!-- fx:issue v1 docs -->\n## Summary\nFix a typo."
        })) },
        { "when": "Triage GitHub issue #2", "reply": report(json!({
            "state": "ready", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "It crashes.",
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
                .contains("is ready to propose"),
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
            "state": "ready", "kind": "docs", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "Fix a typo.",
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
            "state": "ready", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "It crashes.",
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
        { "when": "Triage GitHub issue #3", "reply": report(json!({ "state": "needs_info", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "s" })) },
        { "when": "not accepted", "reply": report(json!({
            "state": "needs_info", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "Which page crashes?",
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
            "state": "ready", "kind": "docs", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "Fix a typo.",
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

fn ready(kind: &str) -> String {
    report(json!({
        "state": "ready", "kind": kind, "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "Clear.",
        "body": format!("<!-- fx:issue v1 {kind} -->\n## Summary\nClear.")
    }))
}

fn triaged_event(issue: u64, basis: &str) -> String {
    format!(
        r#"{{"at":1,"project":"test/app","issue":{issue},"type":"triaged","verdict":{{"state":"ready","kind":"bug","summary":"s"}},"basis":"{basis}"}}
"#
    )
}

#[test]
fn all_triages_only_the_untriaged_issues() {
    let sandbox = Sandbox::new(json!([
        { "number": 1, "title": "One", "body": "a" },
        { "number": 2, "title": "Done", "body": "b" },
        { "number": 3, "title": "Three", "body": "c" },
        { "number": 4, "title": "Stale", "body": "d" },
        { "number": 5, "title": "Live", "body": "e" },
        { "number": 6, "title": "Queued", "body": "f", "labels": ["fx: queued"] }
    ]));
    std::fs::write(
        sandbox.home.join("events.jsonl"),
        [
            triaged_event(2, "current"),
            triaged_event(4, "old"),
            r#"{"at":1,"project":"test/app","issue":5,"type":"started","branch":"fx/5-live","base":"main","yolo":false}
"#
            .into(),
        ]
        .concat(),
    )
    .unwrap();
    sandbox.script(json!([
        { "when": "Triage GitHub issue #1", "reply": ready("bug") },
        { "when": "Triage GitHub issue #3", "reply": ready("docs") }
    ]));
    let out = sandbox.fx(&["triage", "--all"]);
    assert!(out.status.success(), "{}", text(&out));
    let shown = text(&out);
    assert!(shown.contains("Triaging 2 issues"), "{shown}");
    let at = |n: u64| {
        shown
            .find(&format!("https://github.com/test/app/issues/{n}"))
            .unwrap_or_else(|| panic!("#{n} in {shown}"))
    };
    assert!(at(3) < at(1), "newest first: {shown}");
    for number in [1, 3] {
        assert!(sandbox.labels(number).contains(&"fx: ready".into()));
    }
    for number in [2, 4, 5] {
        assert!(sandbox.issue(number)["comments"].is_null(), "#{number}");
    }
    assert!(!sandbox.labels(6).contains(&"fx: ready".into()));
}

#[test]
fn all_with_nothing_to_triage_says_so() {
    let sandbox = Sandbox::new(json!([{ "number": 2, "title": "Done", "body": "b" }]));
    std::fs::write(sandbox.home.join("events.jsonl"), triaged_event(2, "x")).unwrap();
    let out = sandbox.fx(&["triage", "--all"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("Nothing to triage"), "{}", text(&out));
}

#[test]
fn all_skips_a_closed_issue_with_no_verdict() {
    let sandbox = Sandbox::new(json!([
        { "number": 4, "title": "Done", "body": "b", "state": "closed", "closedAt": "2026-10-20T09:00:00Z" },
    ]));
    let out = sandbox.fx(&["triage", "--all"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("Nothing to triage"), "{}", text(&out));
    assert!(sandbox.issue(4)["comments"].is_null());
}

#[test]
fn all_cannot_be_combined_with_numbers() {
    let sandbox = Sandbox::new(json!([{ "number": 1, "title": "One", "body": "a" }]));
    let out = sandbox.fx(&["triage", "--all", "1"]);
    assert!(!out.status.success(), "{}", text(&out));
    assert!(sandbox.events().is_empty());
}

#[test]
fn triage_needs_numbers_or_all() {
    let sandbox = Sandbox::new(json!([]));
    let out = sandbox.fx(&["triage"]);
    assert!(!out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("--all"), "{}", text(&out));
}

#[test]
fn all_with_one_ready_issue_does_not_offer_to_propose() {
    let sandbox = Sandbox::new(json!([{ "number": 1, "title": "One", "body": "a" }]));
    sandbox.script(json!([{ "when": "Triage GitHub issue #1", "reply": ready("bug") }]));
    let out = sandbox.fx_typing(&["triage", "--all"], "y\n");
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("Start it now?"), "{}", text(&out));
}

#[test]
fn a_verdict_on_github_counts_on_a_computer_with_no_log() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Reminders", "body": "<!-- fx:issue v1 bug -->\n## Summary\nA retry sends twice.", "labels": ["bug", "fx: ready"] },
        { "number": 13, "title": "Not planned", "body": "meh", "labels": ["wontfix"] },
        { "number": 14, "title": "Untouched", "body": "x" }
    ]));
    let shown = text(&sandbox.fx(&["issues"]));
    assert_eq!(shown.matches("not triaged").count(), 1, "{shown}");
    assert!(shown.contains("not triaged · fx triage 14"), "{shown}");
    assert!(!shown.contains("stale"), "{shown}");
    sandbox.script(json!([{ "when": "Triage GitHub issue #14", "reply": ready("bug") }]));
    let out = sandbox.fx(&["triage", "--all"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(sandbox.issue(12)["comments"].is_null());
    assert!(sandbox.issue(13)["comments"].is_null());
    assert!(sandbox.labels(14).contains(&"fx: ready".into()));
}

fn ended_and_cost(sandbox: &Sandbox) -> (Value, Value) {
    let ended = sandbox
        .events()
        .into_iter()
        .find(|e| e["type"] == "attempt_ended")
        .unwrap();
    let costs = std::fs::read_to_string(sandbox.home.join("costs.jsonl")).unwrap();
    (
        ended,
        serde_json::from_str(costs.lines().next().unwrap()).unwrap(),
    )
}

#[test]
fn an_attempt_records_the_tokens_and_model_its_agent_reports() {
    let sandbox = Sandbox::new(json!([{ "number": 1, "title": "Typo", "body": "teh" }]));
    sandbox.script(json!([{
        "when": "Triage GitHub issue #1",
        "reply": ready("docs"),
        "usage": { "totalTokens": 10, "inputTokens": 3, "outputTokens": 4, "cachedReadTokens": 2, "cachedWriteTokens": 1 },
        "model": "claude-sonnet-4-5"
    }]));
    let out = sandbox.fx(&["triage", "1"]);
    assert!(out.status.success(), "{}", text(&out));
    let tokens = json!({ "input": 3, "output": 4, "cache_read": 2, "cache_write": 1 });
    let (ended, cost) = ended_and_cost(&sandbox);
    for line in [&ended, &cost] {
        assert_eq!(line["tokens"], tokens, "{line}");
        assert_eq!(line["model_id"], "claude-sonnet-4-5", "{line}");
    }
    assert_eq!(cost["model"], "sonnet");
}

#[test]
fn an_attempts_tokens_are_summed_over_its_turns() {
    let sandbox = Sandbox::new(json!([{ "number": 1, "title": "Typo", "body": "teh" }]));
    sandbox.script(json!([
        {
            "when": "Triage GitHub issue #1",
            "reply": "no report",
            "usage": { "totalTokens": 10, "inputTokens": 3, "outputTokens": 4, "cachedReadTokens": 2, "cachedWriteTokens": 1 }
        },
        {
            "when": "Your report was not accepted",
            "reply": ready("docs"),
            "usage": { "totalTokens": 30, "inputTokens": 20, "outputTokens": 10 }
        }
    ]));
    let out = sandbox.fx(&["triage", "1"]);
    assert!(out.status.success(), "{}", text(&out));
    let tokens = json!({ "input": 23, "output": 14, "cache_read": 2, "cache_write": 1 });
    let (ended, cost) = ended_and_cost(&sandbox);
    assert_eq!(ended["tokens"], tokens, "{ended}");
    assert_eq!(cost["tokens"], tokens, "{cost}");
}

#[test]
fn an_agent_that_reports_no_usage_leaves_tokens_out() {
    let sandbox = Sandbox::new(json!([{ "number": 1, "title": "Typo", "body": "teh" }]));
    sandbox.script(json!([{ "when": "Triage GitHub issue #1", "reply": ready("docs") }]));
    let out = sandbox.fx(&["triage", "1"]);
    assert!(out.status.success(), "{}", text(&out));
    let (ended, cost) = ended_and_cost(&sandbox);
    for line in [&ended, &cost] {
        assert!(line.get("tokens").is_none(), "{line}");
        assert!(line.get("model_id").is_none(), "{line}");
        assert_eq!(line["usd"], 0.25, "{line}");
    }
}

fn needs_info(questions: Value) -> String {
    report(json!({
        "state": "needs_info", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "Which page crashes?",
        "questions": questions,
        "body": "<!-- fx:issue v1 bug -->\n## Summary\nA crash."
    }))
}

fn crash_questions() -> Value {
    json!([
        { "question": "Which page?", "options": ["login", "home"], "recommended": "login" },
        { "question": "What did you see?" }
    ])
}

#[test]
fn answering_posts_one_comment_and_triages_again() {
    let sandbox = Sandbox::new(json!([{ "number": 6, "title": "Crash", "body": "it crashes" }]));
    sandbox.script(json!([
        { "when": "Triage GitHub issue #6", "reply": needs_info(crash_questions()) },
        { "when": "> a blank page", "reply": ready("bug") }
    ]));
    let out = sandbox.fx_typing(&["triage", "6"], "2\na blank page\nn\n");
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("1. login (recommended)"),
        "{}",
        text(&out)
    );
    let comments = sandbox.issue(6)["comments"].clone();
    let comments: Vec<&str> = comments
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert_eq!(comments.len(), 3, "{comments:?}");
    assert_eq!(
        comments[1],
        "**Answers**\n\n1. Which page?\n> home\n\n2. What did you see?\n> a blank page"
    );
    assert!(sandbox.labels(6).contains(&"fx: ready".into()));
}

#[test]
fn later_posts_nothing() {
    let sandbox = Sandbox::new(json!([{ "number": 6, "title": "Crash", "body": "it crashes" }]));
    sandbox.script(
        json!([{ "when": "Triage GitHub issue #6", "reply": needs_info(crash_questions()) }]),
    );
    let out = sandbox.fx_typing(&["triage", "6"], "1\n\n");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(sandbox.issue(6)["comments"].as_array().unwrap().len(), 1);
    assert!(sandbox.labels(6).contains(&"fx: needs info".into()));
}

#[test]
fn without_a_terminal_nothing_is_asked() {
    let sandbox = Sandbox::new(json!([{ "number": 6, "title": "Crash", "body": "it crashes" }]));
    sandbox.script(
        json!([{ "when": "Triage GitHub issue #6", "reply": needs_info(crash_questions()) }]),
    );
    let out = sandbox.fx(&["triage", "6"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("Which page?\n"), "{}", text(&out));
    assert_eq!(sandbox.issue(6)["comments"].as_array().unwrap().len(), 1);
}

#[test]
fn unattended_runs_do_not_answer() {
    let sandbox = Sandbox::new(json!([{ "number": 6, "title": "Crash", "body": "it crashes" }]));
    sandbox.script(
        json!([{ "when": "Triage GitHub issue #6", "reply": needs_info(crash_questions()) }]),
    );
    let out = sandbox.fx_typing_with(&["triage", "6"], "", &[("FACTORY_YES", "1")]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(sandbox.issue(6)["comments"].as_array().unwrap().len(), 1);
}

#[test]
fn go_answers_questions_and_carries_on_when_ready() {
    let sandbox = Sandbox::new(json!([{ "number": 6, "title": "Crash", "body": "it crashes" }]));
    sandbox.script(json!([
        { "when": "Triage GitHub issue #6", "reply": needs_info(crash_questions()) },
        { "when": "> a blank page", "reply": ready("bug") }
    ]));
    let out = sandbox.fx_typing(&["go", "6"], "2\na blank page\n");
    let comments = sandbox.issue(6)["comments"].clone();
    let comments = comments.as_array().unwrap();
    assert_eq!(comments.len(), 3, "{}", text(&out));
    assert_eq!(
        comments[1],
        "**Answers**\n\n1. Which page?\n> home\n\n2. What did you see?\n> a blank page"
    );
    assert!(
        sandbox.events().iter().any(|e| e["type"] == "started"),
        "{}",
        text(&out)
    );
}

#[test]
fn go_asked_later_posts_nothing_and_stops() {
    let sandbox = Sandbox::new(json!([{ "number": 6, "title": "Crash", "body": "it crashes" }]));
    sandbox.script(
        json!([{ "when": "Triage GitHub issue #6", "reply": needs_info(crash_questions()) }]),
    );
    let out = sandbox.fx_typing(&["go", "6"], "1\n\n");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(sandbox.issue(6)["comments"].as_array().unwrap().len(), 1);
    assert!(sandbox.labels(6).contains(&"fx: needs info".into()));
}

#[test]
fn go_asks_nothing_unattended_or_for_several_issues() {
    let sandbox = Sandbox::new(json!([
        { "number": 6, "title": "Crash", "body": "it crashes" },
        { "number": 7, "title": "Crash", "body": "it crashes" }
    ]));
    sandbox.script(json!([
        { "when": "Triage GitHub issue #6", "reply": needs_info(crash_questions()) },
        { "when": "Triage GitHub issue #7", "reply": needs_info(crash_questions()) }
    ]));
    sandbox.fx_typing_with(&["go", "6"], "", &[("FACTORY_YES", "1")]);
    sandbox.fx_typing(&["go", "6", "7"], "1\n\n");
    assert_eq!(sandbox.issue(6)["comments"].as_array().unwrap().len(), 1);
    assert_eq!(sandbox.issue(7)["comments"].as_array().unwrap().len(), 1);
}

#[test]
fn add_files_and_triages_each_idea_and_reports_a_failure() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([{
        "when": "#2: b",
        "reply": report(json!({
            "state": "ready", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "It is b.",
            "body": "<!-- fx:issue v1 bug -->\n## Summary\nb."
        }))
    }]));
    let out = sandbox.fx(&["add", "a\nmore of a", "b"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let shown = text(&out);
    assert!(
        shown.contains("added #1") && shown.contains("added #2"),
        "{shown}"
    );
    assert!(
        shown.contains("https://github.com/test/app/issues/2"),
        "{shown}"
    );
    assert!(!shown.contains("Start it now?"), "{shown}");
    assert!(shown.contains("1 of 2 ideas could not be added"), "{shown}");
    assert_eq!(sandbox.issue(1)["title"], "a");
    assert_eq!(sandbox.issue(1)["body"], "more of a");
    assert!(sandbox.labels(2).contains(&"fx: ready".into()));
    let issues = text(&sandbox.fx(&["issues"]));
    assert!(issues.contains("not triaged"), "{issues}");
}

#[test]
fn add_one_idea_asks_posts_one_comment_and_triages_again() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([
        { "when": "Triage GitHub issue #1", "reply": needs_info(crash_questions()) },
        { "when": "> a blank page", "reply": ready("bug") }
    ]));
    let out = sandbox.fx_typing(&["add", "Crash on login"], "1\na blank page\nn\n");
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("1. login (recommended)"),
        "{}",
        text(&out)
    );
    assert!(text(&out).contains("Start it now?"), "{}", text(&out));
    let comments = sandbox.issue(1)["comments"].clone();
    let comments = comments.as_array().unwrap();
    assert_eq!(comments.len(), 3, "{comments:?}");
    assert_eq!(
        comments[1].as_str().unwrap(),
        "**Answers**\n\n1. Which page?\n> login\n\n2. What did you see?\n> a blank page"
    );
    assert!(sandbox.labels(1).contains(&"fx: ready".into()));
}

#[test]
fn add_one_ready_idea_yes_carries_on_as_go() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([{ "when": "Triage GitHub issue #1", "reply": ready("bug") }]));
    let out = sandbox.fx_typing(&["add", "Crash on login"], "y\n");
    assert!(text(&out).contains("Start it now?"), "{}", text(&out));
    assert!(
        sandbox.events().iter().any(|e| e["type"] == "started"),
        "{}",
        text(&out)
    );
}

#[test]
fn add_one_ready_idea_no_leaves_it_ready() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([{ "when": "Triage GitHub issue #1", "reply": ready("bug") }]));
    let out = sandbox.fx_typing(&["add", "Crash on login"], "n\n");
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("Start it now?"), "{}", text(&out));
    assert!(
        !sandbox.events().iter().any(|e| e["type"] == "started"),
        "{}",
        text(&out)
    );
    assert!(sandbox.labels(1).contains(&"fx: ready".into()));
}

#[test]
fn add_one_idea_later_posts_nothing() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(
        json!([{ "when": "Triage GitHub issue #1", "reply": needs_info(crash_questions()) }]),
    );
    let out = sandbox.fx_typing(&["add", "Crash on login"], "\n");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(sandbox.issue(1)["comments"].as_array().unwrap().len(), 1);
    assert!(sandbox.labels(1).contains(&"fx: needs info".into()));
}

#[test]
fn add_several_ideas_or_no_terminal_asks_nothing() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([
        { "when": "Triage GitHub issue #1", "reply": needs_info(crash_questions()) },
        { "when": "Triage GitHub issue #2", "reply": needs_info(crash_questions()) },
        { "when": "Triage GitHub issue #3", "reply": needs_info(crash_questions()) }
    ]));
    let out = sandbox.fx_typing(
        &["add", "Crash on login", "Blank page"],
        "1\na blank page\n",
    );
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("Which page?\n"), "{}", text(&out));
    assert_eq!(sandbox.issue(1)["comments"].as_array().unwrap().len(), 1);
    assert_eq!(sandbox.issue(2)["comments"].as_array().unwrap().len(), 1);

    let out = sandbox.fx(&["add", "Crash on login"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("Which page?\n"), "{}", text(&out));
    assert_eq!(sandbox.issue(1)["comments"].as_array().unwrap().len(), 1);
}

#[test]
fn a_parent_is_not_triaged() {
    let sandbox = Sandbox::new(json!([
        { "number": 145, "title": "Explore", "labels": ["fx: parent"] }
    ]));
    sandbox.script(json!([]));
    let out = sandbox.fx(&["triage", "145"]);
    assert!(!out.status.success());
    assert!(
        text(&out).contains("#145 is a parent; explore it instead"),
        "{}",
        text(&out)
    );
    assert_eq!(sandbox.labels(145), ["fx: parent"]);
    assert!(sandbox.events().is_empty());
}

#[test]
fn an_explore_verdict_makes_the_issue_a_parent() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Several things", "body": "do a, b and c" }
    ]));
    sandbox.script(json!([{
        "when": "Triage GitHub issue #12",
        "reply": report(json!({
            "state": "explore", "kind": "feature", "summary": "Three asks.",
            "reason": "It holds three separate asks.",
            "body": null
        }))
    }]));
    let out = sandbox.fx(&["triage", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    let labels = sandbox.labels(12);
    assert!(
        labels.contains(&"fx: parent".into()) && !labels.contains(&"fx: needs you".into()),
        "{labels:?}"
    );
    let issue = sandbox.issue(12);
    let comment = issue["comments"][0].as_str().unwrap();
    assert!(
        comment.starts_with("**This issue is too big for one change.** It holds three separate asks. Explore it in `fx ui` to break it down."),
        "{comment}"
    );
}

#[test]
fn an_explore_verdict_without_a_reason_is_sent_back() {
    let sandbox = Sandbox::new(json!([{ "number": 12, "title": "Several things" }]));
    let bad = report(json!({ "state": "explore", "kind": "feature", "summary": "Three asks." }));
    sandbox.script(json!([
        { "when": "Triage GitHub issue #12", "reply": bad.clone() },
        { "when": "explore needs a `reason`", "reply": bad }
    ]));
    let out = sandbox.fx(&["triage", "12"]);
    assert!(!out.status.success(), "{}", text(&out));
    assert!(!sandbox.labels(12).contains(&"fx: parent".into()));
}

fn fake_curl(sandbox: &Sandbox, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    let curl = sandbox.dir.join("bin/curl");
    let script = format!(
        "#!/bin/sh\ncat >/dev/null\nwhile [ $# -gt 1 ]; do [ \"$1\" = --output ] && out=$2; shift; done\nprintf '{body}' > \"$out\"\n"
    );
    std::fs::write(&curl, script).unwrap();
    std::fs::set_permissions(&curl, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn triage_with_screenshot(body: &str) -> (Sandbox, String) {
    let link = "https://github.com/user-attachments/assets/abc";
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Layout breaks", "body": format!("see ![shot]({link})") }
    ]));
    fake_curl(&sandbox, body);
    sandbox.script(json!([{
        "when": "Triage GitHub issue #12",
        "reply": report(json!({
            "state": "ready", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "The layout breaks.",
            "body": "<!-- fx:issue v1 bug -->\n## Summary\nThe layout breaks."
        }))
    }]));
    let out = sandbox.fx(&["triage", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    let transcript =
        std::fs::read_to_string(sandbox.home.join("test__app/transcripts/12/1-triage.log"))
            .unwrap();
    (sandbox, transcript)
}

#[test]
fn a_screenshot_reaches_the_triager_as_a_file_and_the_issue_keeps_its_link() {
    let (sandbox, transcript) = triage_with_screenshot("\\211PNG");
    let images = sandbox.home.join("test__app/images/12");
    let file = std::fs::read_dir(&images)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(file.extension().unwrap(), "png");
    assert!(
        transcript.contains(&format!("![shot]({})", file.display())),
        "{transcript}"
    );
    let body = sandbox.issue(12)["body"].as_str().unwrap().to_string();
    assert!(
        body.contains("see ![shot](https://github.com/user-attachments/assets/abc)"),
        "{body}"
    );
}

#[test]
fn a_screenshot_that_is_not_an_image_stays_a_link_the_triager_is_told_it_cannot_read() {
    let (sandbox, transcript) = triage_with_screenshot("<html>");
    assert!(
        transcript.contains("assets/abc (image could not be read: it is not a PNG"),
        "{transcript}"
    );
    assert!(
        !sandbox
            .home
            .join("test__app/images/12")
            .read_dir()
            .unwrap()
            .any(|_| true)
    );
}
