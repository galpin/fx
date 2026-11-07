mod sandbox;

use sandbox::{Sandbox, text};
use serde_json::json;

#[test]
fn show_prints_the_header_body_and_comments_in_order() {
    let sandbox = Sandbox::new(json!([{
        "number": 12,
        "title": "Reminders send twice",
        "body": "after a retry it sends again",
        "author": { "login": "alice" },
        "createdAt": "2026-10-20T09:00:00Z",
        "labels": ["bug", "fx: ready"],
        "comments": [
            { "author": { "login": "bob" }, "body": "seen it too", "createdAt": "2026-10-21T10:00:00Z" },
            { "author": { "login": "carol" }, "body": "fixed in #13", "createdAt": "2026-10-22T11:00:00Z" }
        ]
    }]));
    let out = sandbox.fx(&["show", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    let shown = text(&out);
    assert!(shown.starts_with("#12 Reminders send twice\n"), "{shown}");
    assert!(
        shown.contains("open, opened by alice on 2026-10-20"),
        "{shown}"
    );
    assert!(shown.contains("labels: bug, fx: ready"), "{shown}");
    assert!(
        shown.contains("https://github.com/test/app/issues/12"),
        "{shown}"
    );
    let body = shown.find("after a retry it sends again").unwrap();
    let bob = shown.find("bob · 2026-10-21").unwrap();
    let carol = shown.find("carol · 2026-10-22").unwrap();
    assert!(body < bob && bob < carol, "{shown}");
    assert!(
        shown.contains("seen it too") && shown.contains("fixed in #13"),
        "{shown}"
    );
    assert!(
        !shown.contains('\x1b'),
        "piped output has colour: {shown:?}"
    );
}

#[test]
fn show_reads_a_closed_issue_as_closed() {
    let sandbox = Sandbox::new(json!([{
        "number": 12,
        "title": "Reminders send twice",
        "author": { "login": "alice" },
        "createdAt": "2026-10-20T09:00:00Z",
        "closedAt": "2026-10-23T12:00:00Z"
    }]));
    let out = sandbox.fx(&["show", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("closed, opened by alice on 2026-10-20"),
        "{}",
        text(&out)
    );
}

#[test]
fn show_says_when_the_issue_does_not_exist() {
    let sandbox = Sandbox::new(json!([{ "number": 12, "title": "Reminders send twice" }]));
    let out = sandbox.fx(&["show", "999"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("#999 does not exist"), "{}", text(&out));
}

#[test]
fn show_json_adds_the_body_and_comments() {
    let sandbox = Sandbox::new(json!([{
        "number": 12,
        "title": "Reminders send twice",
        "body": "after a retry it sends again",
        "labels": ["bug", "fx: ready"],
        "comments": [
            { "author": { "login": "bob" }, "body": "seen it too", "createdAt": "2026-10-21T10:00:00Z" }
        ]
    }]));
    let out = sandbox.fx(&["show", "12", "--json"]);
    assert!(out.status.success(), "{}", text(&out));
    let shown: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        shown,
        json!({
            "number": 12,
            "title": "Reminders send twice",
            "kind": "bug",
            "phase": "ready",
            "needs_you": false,
            "cost": 0.0,
            "pull_request": null,
            "body": "after a retry it sends again",
            "comments": [
                { "author": "bob", "created_at": "2026-10-21T10:00:00Z", "body": "seen it too" }
            ]
        })
    );
}

#[test]
fn show_json_still_fails_for_a_missing_issue() {
    let sandbox = Sandbox::new(json!([{ "number": 12, "title": "Reminders send twice" }]));
    let out = sandbox.fx(&["show", "999", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
}
