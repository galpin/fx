mod sandbox;

use sandbox::{Sandbox, text};
use serde_json::json;

#[test]
fn banner_prints_a_plain_ascii_cat_within_80_columns_and_exits_0() {
    let sandbox = Sandbox::new(json!([]));
    let out = sandbox.fx(&["banner"]);
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    let art = String::from_utf8_lossy(&out.stdout);
    assert!(!art.trim().is_empty(), "{shown}");
    assert!(art.is_ascii(), "{shown}");
    assert!(!art.contains('\u{1b}'), "{shown}");
    assert!(art.lines().all(|line| line.len() <= 80), "{shown}");
}

#[test]
fn banner_runs_outside_a_project_and_exits_0() {
    let dir = std::env::temp_dir().join(format!("fx-banner-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_fx"));
    command
        .arg("banner")
        .current_dir(&dir)
        .stdin(std::process::Stdio::null());
    let out = sandbox::run(command, std::time::Duration::from_secs(60));
    let shown = text(&out);
    assert!(out.status.success(), "{shown}");
    assert!(!out.stdout.is_empty(), "{shown}");
}

#[test]
fn help_lists_banner_with_a_one_line_description() {
    let sandbox = Sandbox::new(json!([]));
    let shown = text(&sandbox.fx(&["--help"]));
    let line = shown
        .lines()
        .find(|line| line.trim_start().starts_with("banner"))
        .unwrap_or_else(|| panic!("banner in {shown}"));
    assert!(line.contains("Print an ASCII art cat"), "{shown}");
}
