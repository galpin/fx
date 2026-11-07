mod sandbox;

use sandbox::{Sandbox, text};
use serde_json::json;

#[test]
fn lists_open_issues_by_number_descending_whatever_their_standing() {
    let sandbox = Sandbox::new(json!([
        { "number": 21, "title": "Snooze", "labels": ["enhancement", "fx: queued"] },
        { "number": 15, "title": "Team defaults", "labels": ["enhancement", "fx: building"] },
        { "number": 18, "title": "Rate limits", "labels": ["bug", "fx: proposed", "fx: needs you"] },
        { "number": 23, "title": "Dark mode" },
    ]));
    let out = sandbox.fx(&["issues"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    let at = |n: &str| {
        shown
            .find(&format!("\n{n} "))
            .unwrap_or_else(|| panic!("{n} in {shown}"))
    };
    assert!(
        at("23") < at("21") && at("21") < at("18") && at("18") < at("15"),
        "{shown}"
    );
    assert!(shown.contains("needs you · fx go 18"), "{shown}");
    assert!(shown.contains("not triaged · fx triage 23"), "{shown}");
    assert!(
        !shown.contains('\u{1b}'),
        "piped output has no escape codes: {shown}"
    );
}

#[test]
fn closed_lists_closed_issues_by_number_descending_in_place_of_open() {
    let sandbox = Sandbox::new(json!([
        { "number": 5, "title": "Shipped last week", "state": "closed", "closedAt": "2026-10-17T09:00:00Z" },
        { "number": 3, "title": "Shipped yesterday", "state": "closed", "closedAt": "2026-10-23T09:00:00Z" },
        { "number": 7, "title": "Still open" },
    ]));
    let out = sandbox.fx(&["issues", "--closed"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    let at = |n: &str| {
        shown
            .find(&format!("\n{n} "))
            .unwrap_or_else(|| panic!("{n} in {shown}"))
    };
    assert!(at("5") < at("3"), "{shown}");
    assert!(!shown.contains("\n7 "), "{shown}");
    let open = text(&sandbox.fx(&["issues"]));
    assert!(open.contains("\n7 ") && !open.contains("\n3 "), "{open}");
}

#[test]
fn a_closed_issue_shows_no_action_even_without_a_verdict() {
    let sandbox = Sandbox::new(json!([
        { "number": 4, "title": "Done", "state": "closed", "closedAt": "2026-10-20T09:00:00Z" },
    ]));
    let shown = text(&sandbox.fx(&["issues", "--closed"]));
    assert!(shown.contains("Done"), "{shown}");
    assert!(!shown.contains("not triaged"), "{shown}");
    assert!(!shown.contains("fx "), "{shown}");
}

#[test]
fn the_closed_option_is_in_the_help() {
    let sandbox = Sandbox::new(json!([]));
    let shown = text(&sandbox.fx(&["issues", "--help"]));
    assert!(shown.contains("--closed"), "{shown}");
}

#[test]
fn bare_fx_lists_issues_like_fx_issues() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Reminders send twice", "labels": ["bug", "fx: needs you"] },
    ]));
    let bare = sandbox.fx(&[]);
    let issues = sandbox.fx(&["issues"]);
    assert!(bare.status.success(), "{}", text(&bare));
    assert_eq!(bare.stdout, issues.stdout);
}

#[test]
fn help_still_lists_every_subcommand() {
    let sandbox = Sandbox::new(json!([]));
    for flag in ["--help", "-h"] {
        let out = sandbox.fx(&[flag]);
        let shown = text(&out);
        assert!(out.status.success(), "{shown}");
        for command in ["init", "issues", "triage", "go", "costs", "settings"] {
            assert!(shown.contains(command), "{flag}: {shown}");
        }
    }
}

#[test]
fn costs_lists_this_projects_attempts_newest_last_with_the_total() {
    let sandbox = Sandbox::new(json!([]));
    std::fs::write(
        sandbox.home.join("costs.jsonl"),
        [
            r#"{"at":30,"project":"test/app","issue":7,"attempt":2,"stage":"build","role":"builder","agent":"claude","model":"standard","tier":"standard","usd":1.25,"secs":120,"outcome":"done"}"#,
            r#"{"at":40,"project":"other/repo","issue":3,"attempt":1,"stage":"build","role":"builder","agent":"claude","model":"standard","tier":"strong","usd":9.0,"secs":60,"outcome":"done"}"#,
            r#"{"at":5,"project":"test/app","issue":7,"estimate":{"low":1.0,"high":2.0}}"#,
            r#"{"at":10,"project":"test/app","issue":7,"attempt":1,"stage":"triage","role":"triager","agent":"claude","model":"cheap","tier":"cheap","usd":0.5,"secs":30,"outcome":"done"}"#,
            r#"{"at":20,"project":"test/app","issue":9,"attempt":1,"stage":"review","role":"reviewer","agent":"claude","model":"strong","tier":"strong","usd":0.25,"secs":45,"outcome":"findings"}"#,
        ]
        .join("\n")
            + "\n",
    )
    .unwrap();
    let out = sandbox.fx(&["costs"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    let at = |n: &str| shown.find(n).unwrap_or_else(|| panic!("{n} in {shown}"));
    assert!(
        at("triage") < at("builder") && at("builder") < at("review"),
        "{shown}"
    );
    assert!(
        !shown.contains("other") && !shown.contains("9.00"),
        "{shown}"
    );
    assert!(
        shown.lines().last().unwrap().starts_with("total") && shown.contains("$2.00"),
        "{shown}"
    );
    assert!(
        !shown.contains('\u{1b}'),
        "piped output has no escape codes: {shown}"
    );
}

#[test]
fn costs_puts_each_issues_total_under_its_attempts() {
    let sandbox = Sandbox::new(json!([]));
    std::fs::write(
        sandbox.home.join("costs.jsonl"),
        [
            r#"{"at":30,"project":"test/app","issue":7,"attempt":2,"stage":"build","role":"builder","agent":"claude","model":"standard","tier":"standard","usd":1.25,"secs":120,"outcome":"done"}"#,
            r#"{"at":10,"project":"test/app","issue":7,"attempt":1,"stage":"triage","role":"triager","agent":"claude","model":"cheap","tier":"cheap","usd":0.5,"secs":30,"outcome":"done"}"#,
            r#"{"at":20,"project":"test/app","issue":9,"attempt":1,"stage":"review","role":"reviewer","agent":"claude","model":"strong","tier":"strong","usd":0.25,"secs":45,"outcome":"findings"}"#,
        ]
        .join("\n")
            + "\n",
    )
    .unwrap();
    let out = sandbox.fx(&["costs"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    let lines: Vec<Vec<&str>> = shown
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();
    let issue_total = |issue: &str| {
        lines
            .iter()
            .position(|cells| cells.first() == Some(&issue) && cells.get(1) == Some(&"total"))
            .unwrap_or_else(|| panic!("issue {issue} total in {shown}"))
    };
    let seven = issue_total("7");
    let nine = issue_total("9");
    assert_eq!(lines[seven], ["7", "total", "$1.75"], "{shown}");
    assert_eq!(lines[seven - 1][..2], ["7", "2"], "{shown}");
    assert_eq!(lines[nine], ["9", "total", "$0.25"], "{shown}");
    assert_eq!(lines[nine - 1][..2], ["9", "1"], "{shown}");
    assert!(seven < nine, "issues in number order: {shown}");
    assert_eq!(lines.last().unwrap(), &["total", "$2.00"], "{shown}");
}

#[test]
fn costs_prints_a_long_model_name_whole() {
    let sandbox = Sandbox::new(json!([]));
    std::fs::write(
        sandbox.home.join("costs.jsonl"),
        r#"{"at":10,"project":"test/app","issue":7,"attempt":1,"stage":"build","role":"builder","agent":"claude","model":"claude-fable-5-1-extended-thinking","tier":"strong","usd":0.5,"secs":30,"outcome":"done"}"#.to_string()
            + "\n",
    )
    .unwrap();
    let out = sandbox.fx(&["costs"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    assert!(
        shown.contains("claude-fable-5-1-extended-thinking "),
        "{shown}"
    );
}

#[test]
fn costs_with_nothing_recorded_says_so_and_exits_successfully() {
    let sandbox = Sandbox::new(json!([]));
    let out = sandbox.fx(&["costs"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    assert!(shown.contains("No costs recorded"), "{shown}");
    assert!(!shown.contains("total"), "{shown}");
}

#[test]
fn shows_each_setting_and_where_it_comes_from() {
    let sandbox = Sandbox::new(json!([]));
    std::fs::create_dir_all(sandbox.repo.join(".factory")).unwrap();
    std::fs::write(
        sandbox.repo.join(".factory/settings.jsonc"),
        "{ \"checkpoints\": \"after build\", \"checks\": { \"test\": \"true\" } }",
    )
    .unwrap();
    std::fs::write(
        sandbox.home.join("settings.jsonc"),
        "{ \"checkpoints\": \"none\" }",
    )
    .unwrap();
    let out = sandbox.fx(&["settings"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    assert!(shown.contains("checkpoints \"none\""), "{shown}");
    assert!(shown.contains("overrides the repository"), "{shown}");
    assert!(shown.contains("factory's default"), "{shown}");
    assert!(shown.contains("keepAttempts true"), "{shown}");
}

#[test]
fn refuses_to_run_outside_a_repository() {
    let sandbox = Sandbox::new(json!([]));
    std::fs::remove_dir_all(sandbox.repo.join(".git")).unwrap();
    let out = sandbox.fx(&["issues"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out).contains("inside a git repository"),
        "{}",
        text(&out)
    );
}

#[test]
fn a_command_that_outlives_its_limit_fails_with_its_output_and_leaves_nothing_running() {
    use std::process::Command;
    use std::time::Duration;

    let mut command = Command::new("sh");
    command.args(["-c", "echo started; sleep 300 & echo $!; wait"]);
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        sandbox::run(command, Duration::from_secs(1))
    }))
    .expect_err("run should panic");
    let message = failure.downcast_ref::<String>().unwrap();
    assert!(message.contains("started"), "{message}");
    let pid: i32 = message
        .lines()
        .find_map(|l| l.trim().parse().ok())
        .unwrap_or_else(|| panic!("sleeper's pid in {message}"));
    let gone = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(50));
        unsafe { libc::kill(pid, 0) != 0 }
    });
    assert!(gone, "sleep {pid} is still running");
}

#[test]
fn roles_lists_each_role_in_the_order_it_runs_then_the_init_roles() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([]));
    sandbox
        .settings(json!({ "verify": "verify", "tiers": { "standard": ["claude/a", "claude/b"] } }));
    let out = sandbox.fx(&["roles"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    let lines: Vec<&str> = shown.lines().collect();
    let names: Vec<&str> = lines
        .iter()
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert_eq!(
        names,
        [
            "ROLE",
            "triager",
            "proposer",
            "builder",
            "verifier",
            "reviewer",
            "lead",
            "scribe",
            "explorer",
            "At",
            "init-checks",
            "init-verify-skill",
            "Limits:"
        ],
        "{shown}"
    );
    let verifier = lines.iter().find(|l| l.starts_with("verifier")).unwrap();
    assert!(
        verifier.contains("verify ")
            && verifier.contains("standard")
            && verifier.contains("claude/a, claude/b")
            && verifier.contains("control-ui, control-cli, openspec-verify-change, verify"),
        "{verifier}"
    );
    let explorer = lines.iter().find(|l| l.starts_with("explorer")).unwrap();
    assert!(
        explorer.contains("explore ")
            && explorer.contains(
                "openspec-explore, blast-radius, principle-sequence-verifiable-units, triage-issue"
            ),
        "{explorer}"
    );
    let builder = lines.iter().find(|l| l.starts_with("builder")).unwrap();
    assert!(
        builder.contains("build, fix") && builder.contains("proposer"),
        "{builder}"
    );
}

#[test]
fn roles_shows_a_replaced_skill_list_and_the_limits() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([]));
    sandbox.settings(
        json!({ "roles": { "builder": { "skills": ["tdd"] } }, "limits": { "fixes": 1 } }),
    );
    let one = text(&sandbox.fx(&["roles", "builder"]));
    assert!(one.contains("skills:\n  - tdd\n---\n"), "{one}");
    let list = text(&sandbox.fx(&["roles"]));
    assert!(
        list.contains("Limits: 1 fix steps for a failing check, 6 lead steps"),
        "{list}"
    );
}

#[test]
fn roles_prints_one_roles_definition() {
    let sandbox = Sandbox::new(json!([]));
    let out = sandbox.fx(&["roles", "builder"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    assert!(
        shown.starts_with("---\nrole: builder\ntier: proposer\n"),
        "{shown}"
    );
    assert!(shown.contains("---\nYou are factory's builder"), "{shown}");
}

#[test]
fn roles_refuses_an_unknown_role() {
    let sandbox = Sandbox::new(json!([]));
    let out = sandbox.fx(&["roles", "nobody"]);
    let shown = text(&out);
    assert!(!out.status.success());
    assert!(
        shown.contains("no role `nobody`") && shown.contains("init-verify-skill"),
        "{shown}"
    );
}

fn json_of(out: &std::process::Output) -> serde_json::Value {
    assert!(out.status.success(), "{}", text(out));
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn issues_json_prints_each_issue_newest_first() {
    let sandbox = Sandbox::new(json!([
        { "number": 18, "title": "Rate limits", "labels": ["bug", "fx: proposed", "fx: needs you"] },
        { "number": 23, "title": "Dark mode" },
        { "number": 5, "title": "Shipped", "state": "closed", "closedAt": "2026-10-17T09:00:00Z" },
    ]));
    let open = json_of(&sandbox.fx(&["issues", "--json"]));
    assert_eq!(
        open,
        json!([
            { "number": 23, "title": "Dark mode", "kind": null, "phase": null, "needs_you": false, "cost": 0.0, "pull_request": null },
            { "number": 18, "title": "Rate limits", "kind": "bug", "phase": "proposed", "needs_you": true, "cost": 0.0, "pull_request": null },
        ])
    );
    let closed = json_of(&sandbox.fx(&["issues", "--closed", "--json"]));
    assert_eq!(closed[0]["number"], 5);
    assert_eq!(closed.as_array().unwrap().len(), 1);
}
