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
    sandbox_with(json!([]), turns)
}

fn sandbox_with(issues: Value, turns: Value) -> Sandbox {
    let sandbox = Sandbox::new(issues);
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

fn commit(sandbox: &Sandbox, path: &str, content: &str) {
    let file = sandbox.repo.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, content).unwrap();
    git(&sandbox.repo, &["add", "-A"]);
    git(&sandbox.repo, &["commit", "-q", "-m", "chore: add a file"]);
}

fn passing() -> Value {
    json!({
        "when": "Find how this project is checked",
        "reply": report(json!({
            "setup": "true",
            "checks": [{ "name": "readme", "command": "test -f README.md", "found": "README.md" }]
        }))
    })
}

fn set_up_but_verify(sandbox: &Sandbox) {
    commit(sandbox, "openspec/config.yaml", "schema: spec-driven\n");
    commit(
        sandbox,
        ".factory/settings.jsonc",
        r#"{ "checks": { "readme": "test -f README.md" }, "fxSkill": "fx" }"#,
    );
}

fn has_setup_branch(sandbox: &Sandbox) -> bool {
    !git(&sandbox.repo, &["branch", "--list", "fx/setup"]).is_empty()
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
fn renames_the_old_label_and_the_issues_keep_it() {
    let issue = json!({
        "number": 12, "title": "A retry sends twice", "body": "b",
        "comments": [], "labels": ["fx: shaping"], "assignees": []
    });
    let sandbox = sandbox_with(json!([issue]), json!([passing(), skiller()]));
    drop_labels(&sandbox, &["bug", "fx: shaping"]);

    let out = yes(&sandbox);
    assert!(out.status.success(), "{}", text(&out));

    let store: Value = serde_json::from_str(&fs::read_to_string(&sandbox.store).unwrap()).unwrap();
    let labels: Vec<&str> = store["labels"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(labels.contains(&"fx: proposing"), "{labels:?}");
    assert!(!labels.contains(&"fx: shaping"), "{labels:?}");
    assert_eq!(sandbox.labels(12), ["fx: proposing"]);
}

#[test]
fn lands_the_confirmed_setup_and_then_says_everything_is_set_up() {
    let passing = json!({
        "when": "follow them:\n\n\nRead, in this checkout",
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
        json!({ "setup": "true", "checks": { "readme": "test -f README.md" }, "verify": "verify", "fxSkill": "fx" })
    );
    let files = git(&sandbox.repo, &["show", "--name-only", "--format=", "HEAD"]);
    assert!(
        files.contains("openspec/config.yaml") && files.contains(".claude/skills/verify/SKILL.md")
    );
    assert!(files.contains(".claude/skills/fx/SKILL.md") && files.contains("AGENTS.md"));
    let agents = git(&sandbox.repo, &["show", "HEAD:AGENTS.md"]);
    assert!(agents.contains(".claude/skills/fx/SKILL.md"), "{agents}");
    assert!(git(&sandbox.repo, &["status", "--porcelain"]).is_empty());
    assert!(git(&sandbox.repo, &["branch", "--list", "fx/setup"]).is_empty());
    let costs = fs::read_to_string(sandbox.home.join("costs.jsonl")).unwrap();
    let roles: Vec<Value> = costs
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap()["role"].clone())
        .collect();
    assert_eq!(roles, ["init-checks", "init-verify-skill"]);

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
        text(&again).contains("factory is set up"),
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

#[test]
fn refuses_a_repository_without_a_commit() {
    let sandbox = sandbox(json!([]));
    git(&sandbox.repo, &["update-ref", "-d", "refs/heads/main"]);
    let out = yes(&sandbox);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("make a first commit"), "{}", text(&out));
}

#[test]
fn refuses_uncommitted_settings() {
    let sandbox = sandbox(json!([passing(), skiller()]));
    fs::create_dir_all(sandbox.repo.join(".factory")).unwrap();
    fs::write(
        sandbox.repo.join(".factory/settings.jsonc"),
        r#"{ "checkpoints": "none" }"#,
    )
    .unwrap();
    let out = yes(&sandbox);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out).contains("commit `.factory`"), "{}", text(&out));
    assert!(sandbox.events().is_empty());
}

#[test]
fn a_blocked_landing_keeps_the_setup_and_a_rerun_lands_it() {
    let sandbox = sandbox(json!([passing(), skiller()]));
    let blocking = sandbox.repo.join(".claude/skills/verify/SKILL.md");
    fs::create_dir_all(blocking.parent().unwrap()).unwrap();
    fs::write(&blocking, "# mine\n").unwrap();

    let out = yes(&sandbox);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("fx init"), "{}", text(&out));
    assert!(has_setup_branch(&sandbox));
    let bots = sandbox.events().len();

    fs::remove_file(&blocking).unwrap();
    let again = yes(&sandbox);
    assert!(again.status.success(), "{}", text(&again));
    assert_eq!(sandbox.events().len(), bots);
    assert_eq!(
        git(&sandbox.repo, &["log", "-1", "--format=%s"]),
        "chore: set up factory"
    );
    assert!(!has_setup_branch(&sandbox));
}

#[test]
fn a_rerun_after_later_lands_without_running_a_bot() {
    let sandbox = sandbox(json!([passing(), skiller()]));
    let out = sandbox.fx_typing(&["init"], "y\ny\ny\nl\n");
    assert!(out.status.success(), "{}", text(&out));
    assert!(has_setup_branch(&sandbox));
    let bots = sandbox.events().len();

    let again = yes(&sandbox);
    assert!(again.status.success(), "{}", text(&again));
    assert_eq!(sandbox.events().len(), bots);
    assert_eq!(
        git(&sandbox.repo, &["log", "-1", "--format=%s"]),
        "chore: set up factory"
    );
    assert!(!has_setup_branch(&sandbox));
}

#[test]
fn commits_only_what_was_accepted() {
    let finder = json!({
        "when": "Find how this project is checked",
        "reply": report(json!({
            "setup": "echo built > build.log",
            "checks": [{ "name": "readme", "command": "test -f README.md", "found": "README.md" }]
        }))
    });
    let skiller = json!({
        "when": "Write the project's verify skill",
        "writes": [
            { "path": ".claude/skills/verify/SKILL.md", "content": "# verify\n" },
            { "path": "notes.md", "content": "scratch\n" }
        ],
        "reply": report(json!({ "outcome": "done", "summary": "Drives the CLI." }))
    });
    let sandbox = sandbox(json!([finder, skiller]));
    let out = yes(&sandbox);
    assert!(out.status.success(), "{}", text(&out));
    let files = git(&sandbox.repo, &["show", "--name-only", "--format=", "HEAD"]);
    let files: Vec<&str> = files.lines().collect();
    assert_eq!(
        files,
        [
            ".claude/skills/fx/SKILL.md",
            ".claude/skills/verify/SKILL.md",
            ".factory/settings.jsonc",
            "AGENTS.md",
            "openspec/config.yaml"
        ]
    );
}

#[test]
fn a_failed_skill_run_lands_nothing() {
    let skiller = json!({
        "when": "Write the project's verify skill",
        "writes": [{ "path": "notes.md", "content": "scratch\n" }],
        "reply": report(json!({ "outcome": "done", "summary": "Could not drive it." }))
    });
    let sandbox = sandbox(json!([skiller]));
    set_up_but_verify(&sandbox);
    let before = git(&sandbox.repo, &["rev-parse", "HEAD"]);
    let out = yes(&sandbox);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(git(&sandbox.repo, &["rev-parse", "HEAD"]), before);
    assert!(!has_setup_branch(&sandbox));
}

#[test]
fn an_existing_label_is_matched_ignoring_case() {
    let sandbox = sandbox(json!([]));
    set_up_but_verify(&sandbox);
    commit(
        &sandbox,
        ".factory/settings.jsonc",
        r#"{ "checks": { "readme": "test -f README.md" }, "verify": "verify", "fxSkill": "fx" }"#,
    );
    let store: Value = serde_json::from_str(&fs::read_to_string(&sandbox.store).unwrap()).unwrap();
    let labels: Vec<String> = store["labels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l.as_str().unwrap().replace("bug", "Bug"))
        .collect();
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    drop_labels(&sandbox, &labels);

    let out = yes(&sandbox);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("factory is set up"), "{}", text(&out));
    let calls = fs::read_to_string(sandbox.store.with_extension("calls")).unwrap();
    assert!(!calls.contains("label create"), "{calls}");
}

#[test]
fn a_declined_verify_skill_is_not_offered_again() {
    let sandbox = sandbox(json!([skiller()]));
    set_up_but_verify(&sandbox);
    let out = sandbox.fx_typing(&["init"], "n\ny\n");
    assert!(out.status.success(), "{}", text(&out));
    let settings = git(&sandbox.repo, &["show", "HEAD:.factory/settings.jsonc"]);
    let settings: Value = serde_json::from_str(&settings).unwrap();
    assert_eq!(
        settings,
        json!({ "checks": { "readme": "test -f README.md" }, "verify": null, "fxSkill": "fx" })
    );

    let again = sandbox.fx(&["init"]);
    assert!(again.status.success(), "{}", text(&again));
    assert!(
        text(&again).contains("factory is set up"),
        "{}",
        text(&again)
    );
}

#[test]
fn end_of_input_at_the_checks_writes_nothing() {
    let sandbox = sandbox(json!([passing(), skiller()]));
    let before = git(&sandbox.repo, &["rev-parse", "HEAD"]);
    let out = sandbox.fx_typing(&["init"], "\x04");
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("nothing was written"), "{}", text(&out));
    assert_eq!(git(&sandbox.repo, &["rev-parse", "HEAD"]), before);
    assert!(!has_setup_branch(&sandbox));
}

#[test]
fn an_edited_check_runs_again() {
    let sandbox = sandbox(json!([passing(), skiller()]));
    let out = sandbox.fx_typing(&["init"], "e\n\nfalse\n\x04");
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("`readme` fails"), "{}", text(&out));
    assert!(!has_setup_branch(&sandbox));
}

#[test]
fn a_dash_drops_the_setup_command_and_a_no_records_both_skills_declined() {
    let sandbox = sandbox(json!([passing(), skiller()]));
    commit(
        &sandbox,
        ".factory/settings.jsonc",
        r#"{ "setup": "make deps" }"#,
    );
    let out = sandbox.fx_typing(&["init"], "e\n-\ntest -e README.md\ny\ny\nn\nn\ny\n");
    assert!(out.status.success(), "{}", text(&out));
    let settings = git(&sandbox.repo, &["show", "HEAD:.factory/settings.jsonc"]);
    let settings: Value = serde_json::from_str(&settings).unwrap();
    assert_eq!(
        settings,
        json!({ "checks": { "readme": "test -e README.md" }, "verify": null, "fxSkill": null })
    );
}
