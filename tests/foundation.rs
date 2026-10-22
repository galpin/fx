mod sandbox;

use sandbox::{Sandbox, text};
use serde_json::json;

#[test]
fn lists_what_needs_you_first_then_changes_in_flight_then_the_queue() {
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
    assert!(at("18") < at("21") && at("21") < at("23"), "{shown}");
    assert!(shown.contains("needs you · fx build 18"), "{shown}");
    assert!(shown.contains("not triaged · fx triage 23"), "{shown}");
    assert!(
        !shown.contains('\u{1b}'),
        "piped output has no escape codes: {shown}"
    );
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
        for command in ["init", "issues", "triage", "shape", "build", "settings"] {
            assert!(shown.contains(command), "{flag}: {shown}");
        }
    }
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
