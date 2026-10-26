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
fn help_lists_banner_with_a_one_line_description() {
    let sandbox = Sandbox::new(json!([]));
    let shown = text(&sandbox.fx(&["--help"]));
    let line = shown
        .lines()
        .find(|line| line.trim_start().starts_with("banner"))
        .unwrap_or_else(|| panic!("banner in {shown}"));
    assert!(line.contains("Print an ASCII art cat"), "{shown}");
}
