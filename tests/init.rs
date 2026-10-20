mod sandbox;

use sandbox::{Sandbox, git, text};
use serde_json::{Value, json};
use std::fs;

fn report(value: Value) -> String {
    format!("Done.\n```json\n{value}\n```\n")
}

fn finder() -> Value {
    json!({
        "when": "Find how this project is checked",
        "reply": report(json!({
            "setup": "true",
            "checks": [
                { "name": "readme", "command": "test -f README.md", "found": "README.md" },
                { "name": "docs", "command": "false", "found": "AGENTS.md" }
            ]
        }))
    })
}

fn skiller() -> Value {
    json!({
        "when": "Write the project's verify skill",
        "writes": [{ "path": ".claude/skills/verify/SKILL.md", "content": "# verify\n" }],
        "reply": report(json!({ "outcome": "done", "summary": "Drives the CLI." }))
    })
}

fn sandbox(turns: Value) -> Sandbox {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(turns);
    let openspec = sandbox.dir.join("bin/openspec");
    fs::write(
        &openspec,
        "#!/bin/sh\nmkdir -p openspec && echo 'schema: spec-driven' > openspec/config.yaml\n",
    )
    .unwrap();
    std::process::Command::new("chmod")
        .arg("+x")
        .arg(&openspec)
        .status()
        .unwrap();
    sandbox
}

fn drop_labels(sandbox: &Sandbox, keep: &[&str]) {
    let mut store: Value =
        serde_json::from_str(&fs::read_to_string(&sandbox.store).unwrap()).unwrap();
    store["labels"] = json!(keep);
    fs::write(&sandbox.store, store.to_string()).unwrap();
}

fn yes(sandbox: &Sandbox) -> std::process::Output {
    sandbox.fx_with(&["init"], &[("FACTORY_YES", "1")])
}

#[test]
fn a_failing_check_stops_init_before_anything_is_written() {
    let sandbox = sandbox(json!([finder(), skiller()]));
    drop_labels(&sandbox, &["bug"]);
    let before = git(&sandbox.repo, &["rev-parse", "HEAD"]);
    // Unattended, "fix" keeps the command, so the failure stops init.
    let out = yes(&sandbox);
    assert!(!out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("`docs` fails"), "{}", text(&out));
    assert_eq!(git(&sandbox.repo, &["rev-parse", "HEAD"]), before);
    assert!(!sandbox.repo.join("openspec").exists());
    assert!(git(&sandbox.repo, &["branch", "--list", "fx/setup"]).is_empty());
}

#[test]
fn lands_the_confirmed_setup_and_then_says_everything_is_set_up() {
    let passing = json!({
        "when": "Find how this project is checked",
        "reply": report(json!({
            "setup": "true",
            "checks": [{ "name": "readme", "command": "test -f README.md", "found": "README.md" }]
        }))
    });
    let sandbox = sandbox(json!([passing, skiller()]));
    drop_labels(&sandbox, &["bug"]);
    let before = git(&sandbox.repo, &["rev-parse", "HEAD"]);

    let out = yes(&sandbox);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        git(
            &sandbox.repo,
            &["rev-list", "--count", &format!("{before}..HEAD")]
        ),
        "1"
    );
    assert_eq!(
        git(&sandbox.repo, &["log", "-1", "--format=%s"]),
        "chore: set up factory"
    );
    let settings = git(&sandbox.repo, &["show", "HEAD:.factory/settings.jsonc"]);
    let settings: Value = serde_json::from_str(&settings).unwrap();
    assert_eq!(
        settings,
        json!({ "setup": "true", "checks": { "readme": "test -f README.md" }, "verify": "verify" })
    );
    let files = git(&sandbox.repo, &["show", "--name-only", "--format=", "HEAD"]);
    assert!(
        files.contains("openspec/config.yaml") && files.contains(".claude/skills/verify/SKILL.md")
    );
    assert!(git(&sandbox.repo, &["status", "--porcelain"]).is_empty());
    assert!(git(&sandbox.repo, &["branch", "--list", "fx/setup"]).is_empty());

    let store = fs::read_to_string(&sandbox.store).unwrap();
    for label in ["fx: needs you", "fx: ready to merge", "question"] {
        assert!(store.contains(label), "{label} was not created");
    }
    let types: Vec<String> = sandbox
        .events()
        .iter()
        .map(|e| e["type"].as_str().unwrap().to_string())
        .filter(|t| !t.starts_with("attempt"))
        .collect();
    assert!(types.is_empty(), "{types:?}");
    assert!(sandbox.events().iter().all(|e| e["issue"] == 0));

    let again = yes(&sandbox);
    assert!(again.status.success(), "{}", text(&again));
    assert!(
        text(&again).contains("everything is set up"),
        "{}",
        text(&again)
    );
    assert_eq!(
        git(&sandbox.repo, &["log", "-1", "--format=%s"]),
        "chore: set up factory"
    );
}

#[test]
fn stops_when_gh_is_not_signed_in() {
    let sandbox = sandbox(json!([]));
    let out = sandbox.fx_with(&["init"], &[("FAKE_GH_SIGNED_OUT", "1")]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("run `gh auth login`"), "{}", text(&out));
}

#[test]
fn without_a_terminal_it_asks_for_one() {
    let sandbox = sandbox(json!([]));
    drop_labels(&sandbox, &[]);
    let out = sandbox.fx(&["init"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out).contains("run it at a terminal"),
        "{}",
        text(&out)
    );
}

#[test]
fn stops_when_the_agent_does_not_start() {
    let sandbox = sandbox(json!([]));
    sandbox.settings(json!({ "agents": { "claude": { "command": "/nonexistent/agent" } } }));
    let out = yes(&sandbox);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out).contains("coding agent does not start"),
        "{}",
        text(&out)
    );
    assert!(text(&out).contains("fx settings"), "{}", text(&out));
}
