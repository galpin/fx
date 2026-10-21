mod sandbox;

use sandbox::{Sandbox, text};
use serde_json::json;

#[test]
fn open_asks_gh_to_show_the_issue_in_the_browser() {
    let sandbox = Sandbox::new(json!([{ "number": 12, "title": "Reminders send twice" }]));
    let out = sandbox.fx(&["open", "12"]);
    assert!(out.status.success(), "{}", text(&out));
    let calls = std::fs::read_to_string(sandbox.store.with_extension("calls")).unwrap();
    assert!(
        calls
            .lines()
            .any(|c| c.starts_with("issue view 12 ") && c.ends_with("--web")),
        "{calls}"
    );
}
