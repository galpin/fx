mod sandbox;

use sandbox::Sandbox;
use serde_json::json;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;

fn agent() -> ureq::Agent {
    ureq::Agent::new_with_config(
        ureq::config::Config::builder()
            .http_status_as_error(false)
            .build(),
    )
}

fn call(
    http: &ureq::Agent,
    base: &str,
    token: &str,
    method: &str,
    path: &str,
) -> (u16, serde_json::Value) {
    send(http, base, token, method, path, "")
}

fn send(
    http: &ureq::Agent,
    base: &str,
    token: &str,
    method: &str,
    path: &str,
    body: &str,
) -> (u16, serde_json::Value) {
    let url = format!("{base}{path}");
    let mut response = match method {
        "POST" => http.post(&url).header("X-Fx-Token", token).send(body),
        "DELETE" => http.delete(&url).header("X-Fx-Token", token).call(),
        _ => http.get(&url).header("X-Fx-Token", token).call(),
    }
    .unwrap();
    let body = response
        .body_mut()
        .read_json::<serde_json::Value>()
        .unwrap();
    (response.status().as_u16(), body)
}

// Starts `fx ui` and reads its address: the running process, the base URL and the token.
fn ui(sandbox: &Sandbox) -> (sandbox::Running, String, String) {
    // The Terminal tab opens $SHELL; a login shell with a profile that prompts would hang the tests.
    let mut fx = sandbox.spawn(&["ui", "--no-open", "--port", "0"], &[("SHELL", "/bin/sh")]);
    let mut url = String::new();
    BufReader::new(fx.0.stdout.take().unwrap())
        .read_line(&mut url)
        .unwrap();
    let (base, token) = url.trim().split_once("/?t=").expect(&url);
    (fx, base.to_string(), token.to_string())
}

// Opens a Server-Sent Events stream over a raw socket; each call returns the next (event, data).
// Each event as its name, data and id.
fn sse(
    base: &str,
    token: &str,
    path: &str,
    last: Option<&str>,
) -> impl FnMut() -> (String, String, String) {
    let mut socket = std::net::TcpStream::connect(base.trim_start_matches("http://")).unwrap();
    let resume = last.map_or(String::new(), |id| format!("Last-Event-ID: {id}\r\n"));
    std::io::Write::write_all(
        &mut socket,
        format!("GET {path}?t={token} HTTP/1.1\r\nHost: fx\r\n{resume}\r\n").as_bytes(),
    )
    .unwrap();
    let mut lines = BufReader::new(socket).lines();
    let (mut event, mut id) = (String::new(), String::new());
    move || loop {
        let line = lines.next().unwrap().unwrap();
        if let Some(name) = line.strip_prefix("event: ") {
            event = name.to_string();
        } else if let Some(at) = line.strip_prefix("id: ") {
            id = at.to_string();
        } else if let Some(data) = line.strip_prefix("data: ") {
            return (std::mem::take(&mut event), data.to_string(), id.clone());
        }
    }
}

#[test]
fn serves_the_page_behind_a_token_and_stops_on_ctrl_c() {
    let sandbox = Sandbox::new(json!([]));
    let (mut fx, base, token) = ui(&sandbox);
    assert!(base.starts_with("http://127.0.0.1:"), "{base}");
    assert_eq!(token.len(), 32, "{token}");

    let http = agent();
    let mut page = http.get(&format!("{base}/?t={token}")).call().unwrap();
    assert_eq!(page.status(), 200);
    assert!(
        page.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    assert!(page.body_mut().read_to_string().unwrap().contains("fx"));
    assert_eq!(http.get(&format!("{base}/")).call().unwrap().status(), 401);
    assert_eq!(
        http.get(&format!("{base}/api/x")).call().unwrap().status(),
        401
    );
    assert_eq!(
        http.get(&format!("{base}/api/x"))
            .header("X-Fx-Token", &token)
            .call()
            .unwrap()
            .status(),
        404
    );
    assert_eq!(
        http.get(&format!("{base}/nope?t={token}"))
            .call()
            .unwrap()
            .status(),
        404
    );

    unsafe { libc::kill(fx.0.id() as i32, libc::SIGINT) };
    let status = fx.0.wait().unwrap();
    assert_eq!(status.code(), Some(130));
}

#[test]
fn refuses_a_port_in_use() {
    let sandbox = Sandbox::new(json!([]));
    let taken = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port().to_string();
    let out = sandbox.fx(&["ui", "--no-open", "--port", &port]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        sandbox::text(&out).contains(&format!("port {port}")),
        "{}",
        sandbox::text(&out)
    );
}

#[test]
fn lists_issues_in_standing_order_and_queues_them() {
    let sandbox = Sandbox::new(json!([
        { "number": 21, "title": "Snooze", "labels": ["enhancement", "fx: queued"] },
        { "number": 15, "title": "Team defaults", "labels": ["enhancement", "fx: building"] },
        { "number": 18, "title": "Rate limits", "labels": ["bug", "fx: proposed", "fx: needs you"] },
        { "number": 12, "title": "Twice", "labels": ["bug"] },
    ]));
    // A queue write starts the issue with the scripted agent, never a real one.
    sandbox.script(json!([]));
    std::fs::write(
        sandbox.home.join("events.jsonl"),
        "{\"at\":1,\"project\":\"test/app\",\"issue\":12,\"type\":\"started\",\"branch\":\"fx/12-x\",\"base\":\"main\",\"yolo\":false}\n{\"at\":2,\"project\":\"test/app\",\"issue\":12,\"type\":\"judged\",\"spec\":\"no\",\"spec_reason\":\"copy\",\"human\":\"merge\",\"human_reason\":\"wide\",\"floors\":[\"Cargo.toml\"]}\n",
    )
    .unwrap();
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    let call = |method: &str, path: &str| call(&http, &base, &token, method, path);

    let (_, runs) = call("GET", "/api/runs");
    assert_eq!(runs["runs"][0]["decision"]["human"], "merge");
    let (_, issues) = call("GET", "/api/issues");
    assert_eq!(issues["repo"], "test/app");
    let numbers: Vec<u64> = issues["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["number"].as_u64().unwrap())
        .collect();
    assert_eq!(numbers, [21, 18, 15, 12]);
    let twelve = &issues["issues"][3];
    assert_eq!(twelve["standing"], "in_flight");
    assert_eq!(twelve["live"], true);
    assert_eq!(twelve["decision"]["floors"], json!(["Cargo.toml"]));
    assert_eq!(issues["issues"][0]["decision"], json!(null));
    assert_eq!(issues["issues"][0]["phase"], "queued");

    let (status, _) = call("POST", "/api/issues/18/queue");
    assert_eq!(status, 200);
    assert!(sandbox.labels(18).contains(&"fx: queued".to_string()));
    let (status, _) = call("POST", "/api/issues/12/queue");
    assert_eq!(status, 500);
    let (status, _) = call("DELETE", "/api/issues/15/queue");
    assert_eq!(status, 500);
    assert!(sandbox.labels(15).contains(&"fx: building".to_string()));
    let (status, error) = call("DELETE", "/api/issues/12/queue");
    assert_eq!(status, 500);
    assert!(error["error"].as_str().unwrap().contains("fx drop 12"));
    let (status, _) = call("DELETE", "/api/issues/21/queue");
    assert_eq!(status, 200);
    assert_eq!(sandbox.labels(21), ["enhancement"]);

    let (status, error) = call("DELETE", "/api/issues/12");
    assert_eq!(status, 500);
    assert!(error["error"].as_str().unwrap().contains("fx drop 12"));
    assert_ne!(sandbox.issue(12)["state"], "closed");
    let (status, _) = call("DELETE", "/api/issues/18");
    assert_eq!(status, 200);
    assert_eq!(sandbox.issue(18)["state"], "closed");
}

#[test]
fn streams_the_projects_events_as_they_land() {
    let sandbox = Sandbox::new(json!([]));
    let line = |project: &str, issue: u64| {
        format!("{{\"at\":1,\"project\":\"{project}\",\"issue\":{issue},\"type\":\"dropped\"}}\n")
    };
    let log = sandbox.home.join("events.jsonl");
    std::fs::write(
        &log,
        format!("{}{}", line("test/app", 1), line("other/app", 2)),
    )
    .unwrap();
    let (_fx, base, token) = ui(&sandbox);
    // A plain socket, since ureq buffers a body far past one event.
    let mut next = sse(&base, &token, "/api/events", None);
    let issue = |(_, data, _): &(String, String, String)| {
        serde_json::from_str::<serde_json::Value>(data).unwrap()["issue"].clone()
    };
    assert_eq!(issue(&next()), 1);
    let mut file = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
    std::io::Write::write_all(
        &mut file,
        (line("other/app", 3) + &line("test/app", 4)).as_bytes(),
    )
    .unwrap();
    let fourth = next();
    assert_eq!(issue(&fourth), 4);
    let mut resumed = sse(&base, &token, "/api/events", Some(&fourth.2));
    std::io::Write::write_all(&mut file, line("test/app", 5).as_bytes()).unwrap();
    assert_eq!(issue(&resumed()), 5);
}

fn report(value: serde_json::Value) -> String {
    format!("Done.\n```json\n{value}\n```\n")
}

#[test]
fn drives_a_queued_issue_to_its_approval_stop() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Reminders send twice", "body": "after a retry" }
    ]));
    sandbox.script(json!([
        {
            "when": "You are factory's triager",
            "reply": report(json!({
                "state": "ready", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "A retry sends twice.",
                "body": "<!-- fx:issue v1 bug -->\n## Summary\nA retry sends twice."
            }))
        },
        {
            "when": "You are factory's proposer",
            "writes": [
                { "path": "openspec/changes/send-once/proposal.md",
                  "content": "## Why\n\nA retry sends a reminder twice.\n\n## What Changes\n\n- Send each reminder once.\n" },
                { "path": "openspec/changes/send-once/tasks.md", "content": "## 1. Send once\n\n- [ ] 1.1 Claim before sending\n" },
                { "path": "openspec/changes/send-once/specs/delivery/spec.md",
                  "content": "## ADDED Requirements\n\n### Requirement: One send per reminder\n\nDelivery SHALL send each reminder once, retried or not.\n\n#### Scenario: A retry\n- **WHEN** a send is retried\n- **THEN** the reminder is sent once\n" }
            ],
            "reply": report(json!({ "proposal": "send-once", "summary": "Send each reminder once." }))
        }
    ]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    let call = |method: &str, path: &str| call(&http, &base, &token, method, path);
    let (_, runs) = call("GET", "/api/runs");
    assert_eq!(runs["limit"], 2);
    assert_eq!(runs["runs"].as_array().unwrap().len(), 0);

    assert_eq!(call("POST", "/api/issues/12/queue").0, 200);
    let started = std::time::Instant::now();
    let run = loop {
        let (_, runs) = call("GET", "/api/runs");
        let run = runs["runs"].get(0).cloned();
        if let Some(run) = run.filter(|r| r["stop"] == "approve" && r["driven"] == false) {
            break run;
        }
        assert!(started.elapsed().as_secs() < 60, "{runs}");
        std::thread::sleep(std::time::Duration::from_millis(200));
    };
    assert_eq!(run["number"], 12);
    assert_eq!(run["lane"], "propose");
    assert_eq!(run["detail"], "Send each reminder once.");
    assert_eq!(run["attempts"].as_array().unwrap().len(), 1);
    assert_eq!(run["attempts"][0]["stage"], "propose");
    assert_eq!(run["attempts"][0]["outcome"], "done");
    let labels = sandbox.labels(12);
    assert!(
        labels.contains(&"fx: proposed".into()) && labels.contains(&"fx: needs you".into()),
        "{labels:?}"
    );

    let (status, limit) = call("POST", "/api/limit/3");
    assert_eq!((status, limit["limit"].as_u64()), (200, Some(3)));
    assert_eq!(call("GET", "/api/runs").1["limit"], 3);
    let (status, error) = call("POST", "/api/runs/x/resume");
    assert_eq!(status, 500);
    assert!(
        error["error"]
            .as_str()
            .unwrap()
            .contains("not an issue number")
    );

    let decide = |body: &str| send(&http, &base, &token, "POST", "/api/runs/12/decide", body);
    let (status, error) = decide(r#"{"action":"merge"}"#);
    assert_eq!(status, 500);
    assert!(
        error["error"]
            .as_str()
            .unwrap()
            .contains("cannot merge #12"),
        "{error}"
    );
    let (status, error) = decide(r#"{"action":"revise"}"#);
    assert_eq!(status, 500);
    assert!(
        error["error"]
            .as_str()
            .unwrap()
            .contains("`notes` is needed"),
        "{error}"
    );
    assert_eq!(decide(r#"{"action":"approve"}"#).0, 200);
    let approved = sandbox
        .events()
        .into_iter()
        .find(|e| e["type"] == "approved")
        .expect("an approval in the log");
    assert_eq!(approved["automatic"], false);
}

#[test]
fn dropping_an_orphaned_change_whose_issue_was_deleted_leaves_the_agents_view() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([]));
    let started = "{\"at\":1,\"project\":\"test/app\",\"issue\":12,\"type\":\"started\",\"branch\":\"fx/12-x\",\"base\":\"main\",\"yolo\":false}\n";
    std::fs::write(sandbox.home.join("events.jsonl"), started).unwrap();
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    let call = |method: &str, path: &str| call(&http, &base, &token, method, path);

    let listed = |runs: &serde_json::Value| {
        runs["runs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["number"] == 12)
    };
    assert!(listed(&call("GET", "/api/runs").1));

    let (status, _) = send(
        &http,
        &base,
        &token,
        "POST",
        "/api/runs/12/decide",
        r#"{"action":"drop"}"#,
    );
    assert_eq!(status, 200);
    assert_eq!(sandbox.events().last().unwrap()["type"], "dropped");
    assert!(!listed(&call("GET", "/api/runs").1));
}

#[test]
fn a_failed_change_is_never_started_by_the_queue_and_resumes_through_decide() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Twice", "labels": ["bug", "fx: queued"] }
    ]));
    sandbox.script(json!([]));
    let log = "{\"at\":1,\"project\":\"test/app\",\"issue\":12,\"type\":\"started\",\"branch\":\"fx/12-x\",\"base\":\"main\",\"yolo\":false}\n{\"at\":2,\"project\":\"test/app\",\"issue\":12,\"type\":\"failed\",\"reason\":\"stuck\"}\n";
    std::fs::write(sandbox.home.join("events.jsonl"), log).unwrap();
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    let call = |method: &str, path: &str| call(&http, &base, &token, method, path);

    let (_, issues) = call("GET", "/api/issues");
    assert_eq!(issues["issues"][0]["live"], true);
    assert_eq!(call("POST", "/api/limit/3").0, 200);
    std::thread::sleep(std::time::Duration::from_secs(1));
    assert_eq!(call("GET", "/api/runs").1["runs"][0]["stop"], json!(null));
    assert!(
        sandbox
            .events()
            .iter()
            .all(|e| e["type"] != "attempt_started"),
        "the queue started a failed change"
    );

    let decide = |body: &str| send(&http, &base, &token, "POST", "/api/runs/12/decide", body);
    let (status, error) = decide(r#"{"action":"resume"}"#);
    assert_eq!(status, 500);
    assert!(
        error["error"]
            .as_str()
            .unwrap()
            .contains("`notes` is needed")
    );
    assert_eq!(
        decide(r#"{"action":"resume","notes":"keep it small"}"#).0,
        200
    );
    let resumed = sandbox
        .events()
        .into_iter()
        .find(|e| e["type"] == "resumed")
        .expect("a resumed event in the log");
    assert_eq!(resumed["notes"], "keep it small");
}

#[test]
fn serves_the_proposal_folder_of_a_proposed_change() {
    let sandbox = Sandbox::new(json!([{ "number": 12, "title": "Twice", "labels": ["bug"] }]));
    sandbox.script(json!([]));
    let worktree = sandbox
        .home
        .join("test__app/worktrees/12/openspec/changes/send-once");
    std::fs::create_dir_all(worktree.join("specs/delivery")).unwrap();
    std::fs::write(worktree.join("proposal.md"), "## Why\n").unwrap();
    std::fs::write(worktree.join("tasks.md"), "- [x] 1.1 a\n- [ ] 1.2 b\n").unwrap();
    std::fs::write(worktree.join("specs/delivery/spec.md"), "## ADDED\n").unwrap();
    std::fs::write(
        sandbox.home.join("events.jsonl"),
        concat!(
            "{\"at\":1,\"project\":\"test/app\",\"issue\":12,\"type\":\"started\",\"branch\":\"fx/12-x\",\"base\":\"main\",\"yolo\":false}\n",
            "{\"at\":2,\"project\":\"test/app\",\"issue\":12,\"type\":\"proposed\",\"proposal\":\"send-once\",\"summary\":\"s\",\"tier\":\"standard\",\"files\":[]}\n"
        ),
    )
    .unwrap();
    let (_fx, base, token) = ui(&sandbox);
    let (status, spec) = call(&agent(), &base, &token, "GET", "/api/runs/12/spec");
    assert_eq!(status, 200);
    assert_eq!(spec["proposal"], "send-once");
    let mut paths: Vec<&str> = spec["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["path"].as_str().unwrap())
        .collect();
    paths.sort_unstable();
    assert_eq!(paths, ["proposal.md", "specs/delivery/spec.md", "tasks.md"]);
    let tasks = spec["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["path"] == "tasks.md")
        .unwrap();
    assert_eq!(tasks["text"], "- [x] 1.1 a\n- [ ] 1.2 b\n");
}

#[test]
fn serves_the_diff_and_a_shell_in_the_worktree() {
    let sandbox = Sandbox::new(json!([{ "number": 12, "title": "Twice", "labels": ["bug"] }]));
    sandbox.script(json!([]));
    let worktree = sandbox.home.join("test__app/worktrees/12");
    sandbox::git(
        &sandbox.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "fx/12-x",
            worktree.to_str().unwrap(),
            "main",
        ],
    );
    std::fs::write(worktree.join("src.js"), "one\n").unwrap();
    sandbox::git(&worktree, &["add", "-A"]);
    sandbox::git(&worktree, &["commit", "-q", "-m", "feat: one"]);
    std::fs::write(worktree.join("README.md"), "# app\nmore\n").unwrap();
    std::fs::write(
        sandbox.home.join("events.jsonl"),
        "{\"at\":1,\"project\":\"test/app\",\"issue\":12,\"type\":\"started\",\"branch\":\"fx/12-x\",\"base\":\"main\",\"yolo\":false}\n",
    )
    .unwrap();
    let (mut fx, base, token) = ui(&sandbox);
    let http = agent();
    let (status, diff) = call(&http, &base, &token, "GET", "/api/runs/12/diff");
    assert_eq!(status, 200);
    assert!(diff["diff"].as_str().unwrap().contains("+more"), "{diff}");
    assert_eq!(diff["recent"], "README.md");
    let (status, _) = send(
        &http,
        &base,
        &token,
        "POST",
        "/api/runs/12/shell/input",
        r#"{"data":"ls\r"}"#,
    );
    assert_eq!(status, 500);
    let (status, opened) = send(&http, &base, &token, "POST", "/api/runs/12/shell", "{}");
    assert_eq!(status, 200);
    assert!(
        opened["path"].as_str().unwrap().ends_with("worktrees/12"),
        "{opened}"
    );
    let mut next = sse(&base, &token, "/api/runs/12/shell", None);
    let (status, _) = send(
        &http,
        &base,
        &token,
        "POST",
        "/api/runs/12/shell/resize",
        r#"{"cols":120,"rows":40}"#,
    );
    assert_eq!(status, 200);
    let (status, _) = send(
        &http,
        &base,
        &token,
        "POST",
        "/api/runs/12/shell/input",
        r#"{"data":"echo fx-$((40+2)); git status --short\r"}"#,
    );
    assert_eq!(status, 200);
    let mut seen = String::new();
    let mut last = String::new();
    while !seen.contains("fx-42") || !seen.contains("README.md") {
        let (event, data, id) = next();
        assert_eq!(event, "data", "{data}");
        seen.push_str(serde_json::from_str::<String>(&data).unwrap().as_str());
        last = id;
    }
    let mut resumed = sse(&base, &token, "/api/runs/12/shell", Some(&last));
    // A background job keeps the pty open after the shell has gone.
    send(
        &http,
        &base,
        &token,
        "POST",
        "/api/runs/12/shell/input",
        r#"{"data":"sleep 5 & echo again\r"}"#,
    );
    let mut seen = String::new();
    while !seen.contains("again\r\n") {
        let (_, data, _) = resumed();
        seen.push_str(serde_json::from_str::<String>(&data).unwrap().as_str());
    }
    assert!(!seen.contains("fx-42"), "{seen}");
    send(
        &http,
        &base,
        &token,
        "POST",
        "/api/runs/12/shell/input",
        r#"{"data":"exit 7\r"}"#,
    );
    let exiting = std::time::Instant::now();
    loop {
        let (event, data, _) = resumed();
        if event == "exited" {
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&data).unwrap()["code"],
                7
            );
            break;
        }
    }
    let (status, _) = send(
        &http,
        &base,
        &token,
        "POST",
        "/api/runs/12/shell/input",
        r#"{"data":"ls\r"}"#,
    );
    assert_eq!(status, 500);
    assert!(exiting.elapsed() < std::time::Duration::from_secs(3));

    let job = format!("sleep {}", 1000 + std::process::id());
    send(&http, &base, &token, "POST", "/api/runs/12/shell", "{}");
    let mut next = sse(&base, &token, "/api/runs/12/shell", None);
    send(
        &http,
        &base,
        &token,
        "POST",
        "/api/runs/12/shell/input",
        &json!({ "data": format!("{job} & echo started$((6*7))\r") }).to_string(),
    );
    let mut seen = String::new();
    while !seen.contains("started42\r\n") {
        seen.push_str(&serde_json::from_str::<String>(&next().1).unwrap());
    }
    unsafe { libc::kill(fx.0.id() as i32, libc::SIGINT) };
    fx.0.wait().unwrap();
    let running = || {
        std::process::Command::new("pgrep")
            .args(["-f", &job])
            .stdout(std::process::Stdio::null())
            .status()
            .unwrap()
            .success()
    };
    let hung_up = std::time::Instant::now();
    while running() {
        assert!(
            hung_up.elapsed() < std::time::Duration::from_secs(3),
            "a background job outlived fx"
        );
    }
}

#[test]
fn serves_one_project_shell_that_outlives_its_stream() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([]));
    let (mut fx, base, token) = ui(&sandbox);
    let http = agent();
    let input = |data: &str| {
        send(
            &http,
            &base,
            &token,
            "POST",
            "/api/shell/input",
            &json!({ "data": data }).to_string(),
        )
    };
    let read_until = |next: &mut dyn FnMut() -> (String, String, String), want: &str| {
        let mut seen = String::new();
        while !seen.contains(want) {
            let (event, data, _) = next();
            assert_eq!(event, "data", "{data}");
            seen.push_str(&serde_json::from_str::<String>(&data).unwrap());
        }
        seen
    };
    assert_eq!(input("ls\r").0, 500);
    let (status, opened) = send(&http, &base, &token, "POST", "/api/shell", "{}");
    assert_eq!(status, 200);
    assert!(
        opened["path"].as_str().unwrap().ends_with("/repo"),
        "{opened}"
    );
    let mut first = sse(&base, &token, "/api/shell", None);
    assert_eq!(
        send(
            &http,
            &base,
            &token,
            "POST",
            "/api/shell/resize",
            r#"{"cols":120,"rows":40}"#
        )
        .0,
        200
    );
    assert_eq!(input("pwd; echo fx-$((40+2))\r").0, 200);
    let seen = read_until(&mut first, "fx-42\r\n");
    assert!(seen.contains("/repo\r\n"), "{seen}");

    assert_eq!(
        send(&http, &base, &token, "POST", "/api/shell", "{}").0,
        200
    );
    let mut second = sse(&base, &token, "/api/shell", None);
    read_until(&mut second, "fx-42\r\n");

    input("sleep 308 & echo started\r");
    read_until(&mut second, "started\r\n");
    drop(first);
    drop(second);
    let running = |name: &str| {
        std::process::Command::new("pgrep")
            .args(["-f", name])
            .status()
            .unwrap()
            .success()
    };
    let mut reopened = sse(&base, &token, "/api/shell", None);
    let seen = read_until(&mut reopened, "started\r\n");
    assert!(seen.contains("sleep 308"), "{seen}");
    assert!(running("sleep 308"));

    input("sleep 309 & echo again\r");
    read_until(&mut reopened, "again\r\n");
    input("exit 7\r");
    loop {
        let (event, data, _) = reopened();
        if event == "exited" {
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&data).unwrap()["code"],
                7
            );
            break;
        }
    }
    assert_eq!(input("ls\r").0, 500);

    send(&http, &base, &token, "POST", "/api/shell", "{}");
    let mut fresh = sse(&base, &token, "/api/shell", None);
    input("sleep 310 & echo started\r");
    read_until(&mut fresh, "started\r\n");
    unsafe { libc::kill(fx.0.id() as i32, libc::SIGINT) };
    fx.0.wait().unwrap();
    let hung_up = std::time::Instant::now();
    while running("sleep 310") {
        assert!(
            hung_up.elapsed() < std::time::Duration::from_secs(3),
            "a background job outlived fx"
        );
    }
    std::process::Command::new("pkill")
        .args(["-f", "sleep 30[89]"])
        .status()
        .ok();
}

#[test]
fn edits_an_issue_and_comments_on_it() {
    let sandbox = Sandbox::new(json!([{ "number": 12, "title": "Twice", "body": "old" }]));
    sandbox.script(json!([]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    let post = |path: &str, body: &str| send(&http, &base, &token, "POST", path, body);
    assert_eq!(
        post(
            "/api/issues/12",
            r#"{"title":"Reminders send twice","body":"new body"}"#
        )
        .0,
        200
    );
    let issue = sandbox.issue(12);
    assert_eq!(issue["title"], "Reminders send twice");
    assert_eq!(issue["body"], "new body");
    assert_eq!(
        post("/api/issues/12", r#"{"title":"  ","body":" "}"#).0,
        200
    );
    assert_eq!(sandbox.issue(12)["title"], "Reminders send twice");
    assert_eq!(sandbox.issue(12)["body"], "new body");
    assert_eq!(post("/api/issues/12/comments", r#"{"body":"  "}"#).0, 500);
    assert_eq!(
        post("/api/issues/12/comments", r#"{"body":"Seen on prod too."}"#).0,
        200
    );
    assert_eq!(sandbox.issue(12)["comments"][0], "Seen on prod too.");
}

#[test]
fn shows_the_projects_repo_branch_and_path() {
    let sandbox = Sandbox::new(json!([]));
    let (_fx, base, token) = ui(&sandbox);
    let (status, project) = call(&agent(), &base, &token, "GET", "/api/project");
    assert_eq!(status, 200, "{project}");
    assert_eq!(project["repo"], "test/app");
    assert_eq!(project["branch"], "main");
    assert!(
        project["path"].as_str().unwrap().ends_with("/repo"),
        "{project}"
    );
}

#[test]
fn creates_an_issue() {
    let sandbox = Sandbox::new(json!([{ "number": 12, "title": "Twice" }]));
    sandbox.script(json!([]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    let post = |body: &str| send(&http, &base, &token, "POST", "/api/issues", body);

    let (status, created) = post(r#"{"title":" Reminders send twice ","body":"Seen on prod."}"#);
    assert_eq!(status, 200, "{created}");
    assert_eq!(created["number"], 13);
    let issue = sandbox.issue(13);
    assert_eq!(issue["title"], "Reminders send twice");
    assert_eq!(issue["body"], "Seen on prod.");

    let (status, created) = post(r#"{"title":"No description"}"#);
    assert_eq!(status, 200, "{created}");
    assert_eq!(created["number"], 14);
    assert_eq!(sandbox.issue(14)["body"], "");

    assert_eq!(post(r#"{"title":"  ","body":"orphan"}"#).0, 500);
    let (_, issues) = send(&http, &base, &token, "GET", "/api/issues", "");
    assert_eq!(issues["issues"].as_array().unwrap().len(), 3, "{issues}");
}

#[test]
fn triages_an_issue_without_queuing_it() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Reminders send twice", "body": "after a retry" }
    ]));
    sandbox.script(json!([{
        "when": "You are factory's triager",
        "reply": report(json!({
            "state": "ready", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "A retry sends twice.",
            "body": "<!-- fx:issue v1 bug -->\n## Summary\nA retry sends twice."
        }))
    }]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();

    let (status, error) = call(&http, &base, &token, "POST", "/api/issues/12/triage");
    assert_eq!(status, 200, "{error}");
    let labels = sandbox.labels(12);
    assert!(
        labels.contains(&"fx: ready".into()) && labels.contains(&"bug".into()),
        "{labels:?}"
    );
    assert!(!labels.contains(&"fx: queued".into()), "{labels:?}");
    assert_eq!(sandbox.issue(12)["comments"].as_array().unwrap().len(), 1);
    let events = sandbox.events();
    assert!(events.iter().all(|e| e["type"] != "started"), "{events:?}");
}

#[test]
fn refuses_to_triage_an_issue_with_a_live_change() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Twice", "labels": ["bug"] }
    ]));
    sandbox.script(json!([]));
    std::fs::write(
        sandbox.home.join("events.jsonl"),
        "{\"at\":1,\"project\":\"test/app\",\"issue\":12,\"type\":\"started\",\"branch\":\"fx/12-x\",\"base\":\"main\",\"yolo\":false}\n",
    )
    .unwrap();
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();

    let (status, error) = call(&http, &base, &token, "POST", "/api/issues/12/triage");
    assert_eq!(status, 500);
    assert!(
        error["error"].as_str().unwrap().contains("fx go 12"),
        "{error}"
    );
    assert_eq!(sandbox.labels(12), ["bug"]);
    assert!(sandbox.issue(12)["comments"].is_null());
}

#[test]
fn lists_a_needs_info_issues_questions_and_posts_the_answers_as_one_comment() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Crash", "body": "it crashes" },
        { "number": 13, "title": "Typo", "body": "teh" }
    ]));
    sandbox.script(json!([{
        "when": "Triage GitHub issue #12",
        "reply": report(json!({
            "state": "needs_info", "kind": "bug", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "Which page crashes?",
            "questions": [
                { "question": "Which page?", "options": ["login", "home"], "recommended": "login" },
                { "question": "What did you see?" }
            ],
            "body": "<!-- fx:issue v1 bug -->\n## Summary\nA crash."
        }))
    }]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    let post = |path: &str, body: &str| send(&http, &base, &token, "POST", path, body);
    let (status, error) = post("/api/issues/12/triage", "");
    assert_eq!(status, 200, "{error}");

    let (_, issues) = call(&http, &base, &token, "GET", "/api/issues");
    let row = |n: u64| {
        issues["issues"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["number"] == n)
            .unwrap()
    };
    assert_eq!(row(12)["questions"][0]["recommended"], "login");
    assert_eq!(row(12)["questions"][1]["options"], json!([]));
    assert_eq!(row(13)["questions"], json!([]));

    let (status, error) = post(
        "/api/issues/12/answers",
        r#"{"answers":["home"],"questions":["Which page?"]}"#,
    );
    assert_eq!(status, 500);
    assert!(error["error"].as_str().unwrap().contains("have changed"));
    assert_eq!(sandbox.issue(12)["comments"].as_array().unwrap().len(), 1);

    let (status, error) = post(
        "/api/issues/12/answers",
        r#"{"answers":["home","a blank page"],"questions":["Which tab?","What did you see?"]}"#,
    );
    assert_eq!(status, 500);
    assert!(error["error"].as_str().unwrap().contains("have changed"));
    assert_eq!(sandbox.issue(12)["comments"].as_array().unwrap().len(), 1);

    let (status, error) = post(
        "/api/issues/12/answers",
        r#"{"answers":["home","a blank page"],"questions":["Which page?","What did you see?"]}"#,
    );
    assert_eq!(status, 200, "{error}");
    let comments = sandbox.issue(12)["comments"].clone();
    assert_eq!(comments.as_array().unwrap().len(), 2);
    assert_eq!(
        comments[1],
        "**Answers**\n\n1. Which page?\n> home\n\n2. What did you see?\n> a blank page"
    );
    assert!(sandbox.labels(12).contains(&"fx: needs info".to_string()));
}

#[test]
fn refuses_to_queue_a_parent() {
    let sandbox = Sandbox::new(json!([
        { "number": 145, "title": "Explore", "labels": ["fx: parent"] }
    ]));
    sandbox.script(json!([]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();

    let (status, error) = call(&http, &base, &token, "POST", "/api/issues/145/queue");
    assert_eq!(status, 500);
    assert!(
        error["error"]
            .as_str()
            .unwrap()
            .contains("#145 is a parent; explore it instead"),
        "{error}"
    );
    assert_eq!(sandbox.labels(145), ["fx: parent"]);
}

#[test]
fn starts_a_yolo_change_and_marks_it_in_both_lists() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Twice" },
        { "number": 13, "title": "Live" },
        { "number": 145, "title": "Explore", "labels": ["fx: parent"] },
    ]));
    sandbox.script(json!([]));
    std::fs::write(
        sandbox.home.join("events.jsonl"),
        "{\"at\":1,\"project\":\"test/app\",\"issue\":13,\"type\":\"started\",\"branch\":\"fx/13-x\",\"base\":\"main\",\"yolo\":false}\n",
    )
    .unwrap();
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    let call = |method: &str, path: &str| call(&http, &base, &token, method, path);

    let (status, error) = call("POST", "/api/issues/13/yolo");
    assert_eq!(status, 500);
    assert!(
        error["error"]
            .as_str()
            .unwrap()
            .contains("#13 already has a change")
    );
    let (status, error) = call("POST", "/api/issues/145/yolo");
    assert_eq!(status, 500);
    assert!(
        error["error"]
            .as_str()
            .unwrap()
            .contains("#145 is a parent"),
        "{error}"
    );
    assert_eq!(sandbox.events().len(), 1);

    assert_eq!(call("POST", "/api/issues/12/yolo").0, 200);
    let started = std::time::Instant::now();
    while !sandbox
        .events()
        .iter()
        .any(|e| e["issue"] == 12 && e["type"] == "started" && e["yolo"] == true)
    {
        assert!(started.elapsed().as_secs() < 60, "{:?}", sandbox.events());
        std::thread::sleep(std::time::Duration::from_millis(200));
    }

    let (_, issues) = call("GET", "/api/issues");
    let yolo = |number: u64| {
        issues["issues"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["number"] == number)
            .unwrap()["yolo"]
            .clone()
    };
    assert_eq!((yolo(12), yolo(13)), (json!(true), json!(false)));
    let (_, runs) = call("GET", "/api/runs");
    let run = |number: u64| {
        runs["runs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["number"] == number)
            .unwrap()["yolo"]
            .clone()
    };
    assert_eq!((run(12), run(13)), (json!(true), json!(false)));
}

#[test]
fn never_drives_a_parent_even_when_it_is_also_queued() {
    let sandbox = Sandbox::new(json!([
        { "number": 145, "title": "Explore", "labels": ["fx: parent", "fx: queued"] }
    ]));
    sandbox.script(json!([]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();

    assert_eq!(call(&http, &base, &token, "POST", "/api/limit/3").0, 200);
    std::thread::sleep(std::time::Duration::from_secs(1));
    assert!(sandbox.events().is_empty(), "{:?}", sandbox.events());
}

#[test]
fn lists_a_parent_with_its_sub_issues_and_marks_them_part_of_it() {
    let body = "<!-- fx:issue v1 explore -->\n## Outcome\nPlan big features.\n\n## Decided\n- Sub-issues are GitHub's\n\n## Later\n- Explore again — after the first merge\n- Name the parent\n";
    let sandbox = Sandbox::new(json!([
        { "number": 140, "title": "Explore", "body": body, "labels": ["fx: parent", "enhancement"],
          "sub_issues": [141, 142, 143, 144] },
        { "number": 141, "title": "Nest", "state": "closed", "labels": ["fx: merged"] },
        { "number": 142, "title": "Show progress", "labels": ["fx: building"] },
        { "number": 143, "title": "Talk it through", "labels": ["fx: queued"] },
        { "number": 144, "title": "Dropped", "state": "closed", "labels": [] },
        { "number": 139, "title": "Cost per stage", "labels": ["enhancement"] },
    ]));
    sandbox.script(json!([]));
    let cost = |issue: u64, usd: f64| {
        format!(
            "{{\"at\":1,\"project\":\"test/app\",\"issue\":{issue},\"attempt\":1,\"stage\":\"build\",\"role\":\"builder\",\"agent\":\"claude\",\"model\":\"m\",\"tier\":\"standard\",\"usd\":{usd},\"secs\":1,\"outcome\":\"done\"}}\n"
        )
    };
    std::fs::write(
        sandbox.home.join("costs.jsonl"),
        [
            cost(140, 0.5),
            cost(141, 1.0),
            cost(142, 0.25),
            cost(139, 9.0),
        ]
        .concat(),
    )
    .unwrap();
    std::fs::write(
        sandbox.home.join("events.jsonl"),
        "{\"at\":1,\"project\":\"test/app\",\"issue\":142,\"type\":\"started\",\"branch\":\"fx/142-x\",\"base\":\"main\",\"yolo\":false}\n",
    )
    .unwrap();
    let (_fx, base, token) = ui(&sandbox);

    let (_, issues) = call(&agent(), &base, &token, "GET", "/api/issues");
    let row = |n: u64| {
        issues["issues"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["number"] == n)
            .unwrap()
            .clone()
    };
    let parent = &row(140)["parent"];
    assert_eq!(
        parent["status"],
        "3 issues · 1 merged · 1 running · 1 queued · 2 later"
    );
    assert_eq!(parent["usd"], 1.75);
    assert_eq!(parent["outline"]["outcome"], "Plan big features.");
    assert_eq!(
        parent["outline"]["decided"],
        json!(["Sub-issues are GitHub's"])
    );
    assert_eq!(
        parent["later"],
        json!([
            { "title": "Explore again", "note": "after the first merge" },
            { "title": "Name the parent", "note": null },
        ])
    );
    let states: Vec<(u64, &str)> = parent["subIssues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["number"].as_u64().unwrap(), s["state"].as_str().unwrap()))
        .collect();
    assert_eq!(states, [(141, "merged"), (142, "running"), (143, "queued")]);
    assert_eq!(parent["subIssues"][1]["phase"], "building");

    assert_eq!(row(142)["partOf"], 140);
    assert_eq!(row(143)["partOf"], 140);
    assert!(row(139).get("partOf").is_none());
    assert!(row(139).get("parent").is_none());
    let calls = std::fs::read_to_string(sandbox.store.with_extension("calls")).unwrap();
    assert_eq!(calls.matches("sub_issues").count(), 1, "{calls}");
}

fn status(http: &ureq::Agent, base: &str, token: &str, method: &str, path: &str) -> u16 {
    let url = format!("{base}{path}");
    let response = match method {
        "DELETE" => http.delete(&url).header("X-Fx-Token", token).call(),
        _ => http.get(&url).header("X-Fx-Token", token).call(),
    };
    response.unwrap().status().as_u16()
}

fn actions(text: &str, actions: serde_json::Value) -> String {
    format!("{text}\n```json\n{}\n```\n", json!({ "actions": actions }))
}

#[test]
fn explores_an_issue_over_several_messages_then_closes_and_records_its_cost() {
    let sandbox = Sandbox::new(json!([
        { "number": 30, "title": "Plan big features", "body": "the big idea",
          "labels": ["enhancement", "fx: ready"], "sub_issues": [31] },
        { "number": 31, "title": "Nest", "labels": ["fx: ready"] },
    ]));
    sandbox.script(json!([
        {
            "when": "You are factory's explorer",
            "delay_ms": 1000,
            "reply": actions("Two parts.", json!([
                { "tool": "add_issue", "list": "next", "title": "One", "summary": "First part" },
                { "tool": "add_issue", "list": "later", "title": "Two", "note": "after One" },
            ]))
        },
        { "when": "Split it", "reply": "Here is no block." },
        {
            "when": "no action was applied: no fenced json block",
            "reply": actions("Dropped it.", json!([
                { "tool": "remove_issue", "id": "d1" },
                { "tool": "remove_issue", "id": "d7" },
                { "tool": "set_outline", "outcome": "Big features are planned.", "decided": ["Two parts"] },
            ]))
        },
    ]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    let call = |method: &str, path: &str| call(&http, &base, &token, method, path);
    let message = |text: &str| {
        send(
            &http,
            &base,
            &token,
            "POST",
            "/api/issues/30/explore/messages",
            &json!({ "text": text }).to_string(),
        )
    };
    let answered = |count: usize| {
        let started = std::time::Instant::now();
        loop {
            let (_, state) = call("GET", "/api/issues/30/explore");
            if state["busy"] == false && state["messages"].as_array().unwrap().len() == count {
                return state;
            }
            assert!(started.elapsed().as_secs() < 30, "{state}");
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    };

    assert_eq!(
        status(&http, &base, &token, "GET", "/api/issues/30/explore"),
        404
    );
    let (code, state) = call("POST", "/api/issues/30/explore");
    assert_eq!(code, 200, "{state}");
    assert_eq!(state["busy"], true);
    assert_eq!(sandbox.labels(30), ["enhancement", "fx: parent"]);
    let body = sandbox.issue(30)["body"].as_str().unwrap().to_string();
    assert!(body.starts_with("<!-- fx:issue v1 explore -->"), "{body}");
    assert!(
        body.contains("<summary>Original issue</summary>\n\nthe big idea"),
        "{body}"
    );
    let (code, error) = message("Too soon");
    assert_eq!(code, 409, "{error}");

    let state = answered(1);
    assert_eq!(state["model"], "claude/sonnet");
    assert_eq!(state["usd"], 0.25);
    assert_eq!(state["messages"][0]["from"], "explorer");
    assert_eq!(state["messages"][0]["text"], "Two parts.");
    assert_eq!(state["messages"][0]["actions"][0]["id"], "d1");
    assert_eq!(
        state["next"],
        json!([{ "id": "d1", "title": "One", "summary": "First part", "note": null }])
    );
    assert_eq!(
        state["later"],
        json!([{ "id": "l1", "title": "Two", "note": "after One" }])
    );
    assert_eq!(
        state["filed"],
        json!([{ "id": "#31", "number": 31, "title": "Nest", "state": "waiting", "readOnly": false, "edited": false, "removed": false }])
    );

    assert_eq!(message("Split it").0, 200);
    let state = answered(3);
    assert_eq!(
        state["messages"][1],
        json!({ "from": "you", "text": "Split it" })
    );
    assert_eq!(
        state["messages"][2]["refused"],
        json!(["no action was applied: no fenced json block"])
    );
    assert_eq!(state["next"].as_array().unwrap().len(), 1);

    assert_eq!(message("Go on").0, 200);
    let state = answered(5);
    assert_eq!(state["next"], json!([]));
    assert_eq!(state["messages"][4]["refused"], json!(["there is no d7"]));
    assert_eq!(state["outline"]["outcome"], "Big features are planned.");
    let (_, again) = call("POST", "/api/issues/30/explore");
    assert_eq!(again["messages"].as_array().unwrap().len(), 5);
    let (_, listed) = call("GET", "/api/explore");
    assert_eq!(
        listed,
        json!([{ "key": "#30", "number": 30, "title": "Plan big features", "busy": false, "drafts": 0, "usd": 0.75 }])
    );

    assert_eq!(
        status(&http, &base, &token, "DELETE", "/api/issues/30/explore"),
        200
    );
    assert_eq!(
        status(&http, &base, &token, "GET", "/api/issues/30/explore"),
        404
    );
    let started = std::time::Instant::now();
    let cost = loop {
        let costs = std::fs::read_to_string(sandbox.home.join("costs.jsonl")).unwrap_or_default();
        if let Some(line) = costs.lines().next() {
            break serde_json::from_str::<serde_json::Value>(line).unwrap();
        }
        assert!(started.elapsed().as_secs() < 10, "no cost recorded");
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    assert_eq!(
        (
            &cost["issue"],
            &cost["attempt"],
            &cost["stage"],
            &cost["role"]
        ),
        (&json!(30), &json!(1), &json!("explore"), &json!("explorer"))
    );
    assert_eq!(
        (&cost["usd"], &cost["outcome"]),
        (&json!(0.25), &json!("done"))
    );
    let transcript = sandbox.home.join("test__app/transcripts/30/1-explore.log");
    let transcript = std::fs::read_to_string(&transcript).unwrap();
    assert!(transcript.contains("Go on"), "{transcript}");
}

#[test]
fn refuses_to_explore_an_issue_with_a_live_change() {
    let sandbox = Sandbox::new(json!([
        { "number": 12, "title": "Twice", "labels": ["bug", "fx: building"] }
    ]));
    sandbox.script(json!([]));
    std::fs::write(
        sandbox.home.join("events.jsonl"),
        "{\"at\":1,\"project\":\"test/app\",\"issue\":12,\"type\":\"started\",\"branch\":\"fx/12-x\",\"base\":\"main\",\"yolo\":false}\n",
    )
    .unwrap();
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();

    let (code, error) = call(&http, &base, &token, "POST", "/api/issues/12/explore");
    assert_eq!(code, 500);
    assert_eq!(
        error["error"],
        "#12 has a change; drop it with `fx drop 12` first"
    );
    assert_eq!(sandbox.labels(12), ["bug", "fx: building"]);
    assert_eq!(
        status(&http, &base, &token, "GET", "/api/issues/12/explore"),
        404
    );
    assert_eq!(
        status(&http, &base, &token, "DELETE", "/api/issues/12/explore"),
        404
    );
}

fn settled(http: &ureq::Agent, base: &str, token: &str, count: usize) -> serde_json::Value {
    settled_on(http, base, token, 30, count)
}

fn settled_on(
    http: &ureq::Agent,
    base: &str,
    token: &str,
    number: u64,
    count: usize,
) -> serde_json::Value {
    let started = std::time::Instant::now();
    loop {
        let (_, state) = call(
            http,
            base,
            token,
            "GET",
            &format!("/api/issues/{number}/explore"),
        );
        if state["busy"] == false && state["messages"].as_array().unwrap().len() == count {
            return state;
        }
        assert!(started.elapsed().as_secs() < 30, "{state}");
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn triaged_ready() -> serde_json::Value {
    json!({
        "when": "You are factory's triager",
        "reply": report(json!({
            "state": "ready", "kind": "feature", "spec": "no", "spec_reason": "copy only", "human": "none", "human_reason": "a few lines", "summary": "Clear.",
            "body": "<!-- fx:issue v1 feature -->\n## Summary\nClear."
        }))
    })
}

#[test]
fn files_the_drafts_applies_pending_changes_and_triages() {
    let sandbox = Sandbox::new(json!([
        { "number": 30, "title": "Plan big features", "body": "the big idea",
          "labels": ["fx: parent"], "sub_issues": [31, 32] },
        { "number": 31, "title": "Nest", "labels": ["fx: ready"] },
        { "number": 32, "title": "Drop me", "labels": ["fx: ready"] },
    ]));
    sandbox.script(json!([
        {
            "when": "You are factory's explorer",
            "reply": actions("Plan.", json!([
                { "tool": "add_issue", "list": "next", "title": "One", "summary": "First part" },
                { "tool": "add_issue", "list": "next", "title": "Two", "summary": "Second part" },
                { "tool": "add_issue", "list": "later", "title": "Three" },
                { "tool": "edit_issue", "id": "#31", "title": "Nested", "summary": "New body" },
                { "tool": "remove_issue", "id": "#32" },
                { "tool": "set_outline", "outcome": "Planned.", "decided": ["Two parts"] },
            ]))
        },
        {
            "when": "d1 is now #33",
            "reply": actions("Filed.", json!([]))
        },
        triaged_ready(),
        triaged_ready(),
        triaged_ready(),
    ]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();

    let response = http
        .post(&format!("{base}/api/issues/30/explore/file"))
        .header("X-Fx-Token", &token)
        .send("")
        .unwrap();
    assert_eq!(response.status().as_u16(), 404);
    call(&http, &base, &token, "POST", "/api/issues/30/explore");
    let state = settled(&http, &base, &token, 1);
    assert_eq!(
        state["filed"][0],
        json!({ "id": "#31", "number": 31, "title": "Nested", "state": "waiting",
                "readOnly": false, "edited": true, "removed": false })
    );
    assert_eq!(state["filed"][1]["removed"], true);

    let (code, error) = call(&http, &base, &token, "POST", "/api/issues/30/explore/file");
    assert_eq!(code, 200, "{error}");
    let state = settled(&http, &base, &token, 2);
    let text = state["messages"][1]["text"].as_str().unwrap();
    assert_eq!(state["messages"][1]["from"], "factory");
    assert!(
        text.contains("d1 is now #33") && text.contains("d2 is now #34"),
        "{text}"
    );
    assert_eq!(state["next"], json!([]));
    assert_eq!(state["filed"].as_array().unwrap().len(), 3);

    assert_eq!(sandbox.issue(30)["sub_issues"], json!([31, 32, 33, 34]));
    let body = sandbox.issue(30)["body"].as_str().unwrap().to_string();
    assert!(
        body.contains("## Outcome\nPlanned.") && body.contains("- Two parts"),
        "{body}"
    );
    assert!(body.contains("## Later\n- Three"), "{body}");
    assert_eq!(sandbox.issue(33)["title"], "One");
    assert!(
        sandbox.issue(33)["body"]
            .as_str()
            .unwrap()
            .contains("First part")
    );
    assert_eq!(sandbox.issue(34)["title"], "Two");
    assert_eq!(sandbox.issue(31)["title"], "Nested");
    assert!(
        sandbox.issue(31)["body"]
            .as_str()
            .unwrap()
            .contains("New body")
    );
    assert_eq!(sandbox.issue(32)["state"], "closed");
    for triaged in [31, 33, 34] {
        assert!(
            sandbox.labels(triaged).contains(&"fx: ready".into()),
            "{triaged}"
        );
        assert_eq!(
            sandbox.issue(triaged)["comments"].as_array().map(Vec::len),
            Some(1)
        );
    }
    assert!(sandbox.issue(32).get("comments").is_none());

    let (code, error) = send(
        &http,
        &base,
        &token,
        "POST",
        "/api/issues/30/explore/messages",
        &json!({ "text": "Thanks" }).to_string(),
    );
    assert_eq!(code, 200, "{error}");
    settled(&http, &base, &token, 4);
}

#[test]
fn a_failing_create_stops_filing_and_leaves_the_rest_as_drafts() {
    let sandbox = Sandbox::new(json!([
        { "number": 30, "title": "Plan", "body": "idea", "labels": ["fx: parent"] },
    ]));
    sandbox.script(json!([
        {
            "when": "You are factory's explorer",
            "reply": actions("Plan.", json!([
                { "tool": "add_issue", "list": "next", "title": "One", "summary": "a" },
                { "tool": "add_issue", "list": "next", "title": "[fail] Two", "summary": "b" },
            ]))
        },
        triaged_ready(),
    ]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    call(&http, &base, &token, "POST", "/api/issues/30/explore");
    settled(&http, &base, &token, 1);

    call(&http, &base, &token, "POST", "/api/issues/30/explore/file");
    let state = settled(&http, &base, &token, 2);
    let text = state["messages"][1]["text"].as_str().unwrap();
    assert!(
        text.contains("Filing stopped") && text.contains("could not create"),
        "{text}"
    );
    assert_eq!(sandbox.issue(31)["title"], "One");
    assert_eq!(sandbox.issue(30)["sub_issues"], json!([31]));
    assert_eq!(state["next"].as_array().unwrap().len(), 1);
    assert_eq!(state["next"][0]["id"], "d2");
    assert!(sandbox.labels(31).contains(&"fx: ready".into()));
}

#[test]
fn a_failing_parent_write_still_triages_the_filed_drafts() {
    let sandbox = Sandbox::new(json!([
        { "number": 30, "title": "Plan", "body": "idea", "labels": ["fx: parent"] },
    ]));
    sandbox.script(json!([
        {
            "when": "You are factory's explorer",
            "reply": actions("Plan.", json!([
                { "tool": "add_issue", "list": "next", "title": "One", "summary": "a" },
                { "tool": "set_outline", "outcome": "[fail-body]", "decided": [] },
            ]))
        },
        triaged_ready(),
    ]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    call(&http, &base, &token, "POST", "/api/issues/30/explore");
    settled(&http, &base, &token, 1);

    call(&http, &base, &token, "POST", "/api/issues/30/explore/file");
    let state = settled(&http, &base, &token, 2);
    let text = state["messages"][1]["text"].as_str().unwrap();
    assert!(
        text.contains("Filing stopped") && text.contains("#31 is triaged"),
        "{text}"
    );
    assert_eq!(state["next"], json!([]));
    assert!(sandbox.labels(31).contains(&"fx: ready".into()));
}

#[test]
fn a_sub_issue_queued_after_its_edit_is_reported_and_left_unchanged() {
    let sandbox = Sandbox::new(json!([
        { "number": 30, "title": "Plan", "body": "idea", "labels": ["fx: parent"],
          "sub_issues": [31, 32, 33] },
        { "number": 31, "title": "Nest", "labels": ["fx: ready"] },
        { "number": 32, "title": "Queued", "labels": ["fx: queued"] },
        { "number": 33, "title": "Done", "state": "closed", "labels": ["fx: merged"] },
    ]));
    sandbox.script(json!([{
        "when": "You are factory's explorer",
        "reply": actions("Edit.", json!([{ "tool": "edit_issue", "id": "#31", "title": "Renamed" }]))
    }]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    call(&http, &base, &token, "POST", "/api/issues/30/explore");
    let state = settled(&http, &base, &token, 1);
    assert_eq!(state["filed"][1]["readOnly"], true);
    assert_eq!(state["filed"][2]["state"], "merged");

    let mut store: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&sandbox.store).unwrap()).unwrap();
    store["issues"][1]["labels"] = json!(["fx: queued"]);
    std::fs::write(&sandbox.store, store.to_string()).unwrap();

    call(&http, &base, &token, "POST", "/api/issues/30/explore/file");
    let state = settled(&http, &base, &token, 2);
    let text = state["messages"][1]["text"].as_str().unwrap();
    assert!(text.contains("#31 is queued now"), "{text}");
    assert_eq!(sandbox.issue(31)["title"], "Nest");
    assert_eq!(state["filed"][0]["edited"], false);

    let transcript = sandbox.home.join("test__app/transcripts/30/1-explore.log");
    let transcript = std::fs::read_to_string(&transcript).unwrap();
    for line in [
        "#31: Nest (waiting)",
        "#32: Queued (queued)",
        "#33: Done (merged)",
    ] {
        assert!(transcript.contains(line), "{transcript}");
    }
}

fn draft_settled(
    http: &ureq::Agent,
    base: &str,
    token: &str,
    key: &str,
    count: usize,
) -> serde_json::Value {
    let started = std::time::Instant::now();
    loop {
        let (_, state) = call(http, base, token, "GET", &format!("/api/explore/{key}"));
        if state["busy"] == false && state["messages"].as_array().unwrap().len() == count {
            return state;
        }
        assert!(started.elapsed().as_secs() < 30, "{state}");
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn explore_cost(sandbox: &Sandbox) -> serde_json::Value {
    let started = std::time::Instant::now();
    loop {
        let costs = std::fs::read_to_string(sandbox.home.join("costs.jsonl")).unwrap_or_default();
        let explore = costs
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .find(|cost| cost["stage"] == "explore");
        if let Some(cost) = explore {
            return cost;
        }
        assert!(started.elapsed().as_secs() < 10, "no cost recorded");
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn gh_calls(sandbox: &Sandbox) -> Vec<String> {
    std::fs::read_to_string(sandbox.store.with_extension("calls"))
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

#[test]
fn explores_an_idea_with_no_issue_and_discarding_it_writes_nothing_to_github() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([
        {
            "when": "The person's idea:\n\nLet people explore from scratch",
            "reply": actions("Two parts.", json!([
                { "tool": "set_title", "title": "Explore from scratch" },
                { "tool": "add_issue", "list": "next", "title": "One", "summary": "a" },
                { "tool": "add_issue", "list": "next", "title": "Two", "summary": "b" },
            ]))
        },
        {
            "when": "The person has not said what they want to build yet",
            "reply": actions("What shall we build?", json!([]))
        },
    ]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();

    let (code, state) = send(
        &http,
        &base,
        &token,
        "POST",
        "/api/explore",
        &json!({ "idea": "Let people explore from scratch" }).to_string(),
    );
    assert_eq!(code, 200, "{state}");
    assert_eq!(
        (&state["key"], &state["number"]),
        (&json!("d1"), &json!(null))
    );
    assert_eq!(
        state["messages"][0],
        json!({ "from": "you", "text": "Let people explore from scratch" })
    );
    let state = draft_settled(&http, &base, &token, "d1", 2);
    assert_eq!(state["title"], "Explore from scratch");
    assert_eq!(state["next"].as_array().unwrap().len(), 2);

    let (_, other) = call(&http, &base, &token, "POST", "/api/explore");
    assert_eq!(other["key"], "d2");
    let other = draft_settled(&http, &base, &token, "d2", 1);
    assert_eq!(other["title"], "");
    assert_eq!(other["next"], json!([]));

    let (code, listed) = call(&http, &base, &token, "GET", "/api/explore");
    assert_eq!(code, 200, "{listed}");
    assert_eq!(
        listed,
        json!([
            { "key": "d1", "number": null, "title": "Explore from scratch", "busy": false, "drafts": 2, "usd": 0.25 },
            { "key": "d2", "number": null, "title": "", "busy": false, "drafts": 0, "usd": 0.25 },
        ])
    );

    assert_eq!(
        status(&http, &base, &token, "DELETE", "/api/explore/d1"),
        200
    );
    let (_, listed) = call(&http, &base, &token, "GET", "/api/explore");
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(status(&http, &base, &token, "GET", "/api/explore/d1"), 404);
    let cost = explore_cost(&sandbox);
    assert_eq!(
        (
            &cost["issue"],
            &cost["attempt"],
            &cost["stage"],
            &cost["usd"]
        ),
        (&json!(0), &json!(1), &json!("explore"), &json!(0.25))
    );
    let calls = gh_calls(&sandbox);
    assert!(
        calls
            .iter()
            .all(|c| c.starts_with("issue list") || c.starts_with("issue view")),
        "{calls:?}"
    );
    assert!(sandbox.home.join("test__app/transcripts/d1").is_dir());
}

#[test]
fn the_first_filing_creates_the_parent_and_then_files_its_drafts_under_it() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([
        {
            "when": "There is no issue yet",
            "reply": actions("Plan.", json!([
                { "tool": "set_title", "title": "Plan big features" },
                { "tool": "set_outline", "outcome": "Big features are planned.", "decided": ["Start from an idea"] },
                { "tool": "add_issue", "list": "next", "title": "One", "summary": "First part" },
                { "tool": "add_issue", "list": "next", "title": "Two", "summary": "Second part" },
                { "tool": "add_issue", "list": "later", "title": "Three" },
            ]))
        },
        triaged_ready(),
        triaged_ready(),
        {
            "when": "#1 is created as the parent",
            "reply": actions("Filed.", json!([{ "tool": "set_title", "title": "Renamed" }]))
        },
    ]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    send(
        &http,
        &base,
        &token,
        "POST",
        "/api/explore",
        &json!({ "idea": "Plan big features" }).to_string(),
    );
    draft_settled(&http, &base, &token, "d1", 2);
    assert_eq!(
        status(&http, &base, &token, "GET", "/api/issues/1/explore"),
        404
    );

    let (code, error) = call(&http, &base, &token, "POST", "/api/explore/d1/file");
    assert_eq!(code, 200, "{error}");
    let state = draft_settled(&http, &base, &token, "d1", 3);
    let text = state["messages"][2]["text"].as_str().unwrap();
    assert!(
        text.contains("#1 is created as the parent") && text.contains("d2 is now #3"),
        "{text}"
    );
    assert_eq!(state["number"], 1);

    let parent = sandbox.issue(1);
    assert_eq!(parent["title"], "Plan big features");
    assert_eq!(sandbox.labels(1), ["fx: parent"]);
    let body = parent["body"].as_str().unwrap();
    assert!(body.starts_with("<!-- fx:issue v1 explore -->"), "{body}");
    assert!(
        body.contains("## Outcome\nBig features are planned.")
            && body.contains("## Later\n- Three"),
        "{body}"
    );
    assert!(!body.contains("Original issue"), "{body}");
    assert_eq!(parent["sub_issues"], json!([2, 3]));
    for sub in [2, 3] {
        assert!(sandbox.labels(sub).contains(&"fx: ready".into()), "{sub}");
    }
    let calls = gh_calls(&sandbox);
    let at = |needle: &dyn Fn(&String) -> bool| calls.iter().position(needle).unwrap();
    let created = at(&|c| c.starts_with("issue create") && c.contains("Plan big features"));
    let labelled = at(&|c| c.contains("--add-label") && c.contains("fx: parent"));
    let drafted = at(&|c| c.starts_with("issue create") && c.contains("One"));
    assert!(created < labelled && labelled < drafted, "{calls:?}");

    let (_, same) = call(&http, &base, &token, "GET", "/api/issues/1/explore");
    assert_eq!((&same["number"], &same["key"]), (&json!(1), &json!("d1")));
    let (code, error) = send(
        &http,
        &base,
        &token,
        "POST",
        "/api/issues/1/explore/messages",
        &json!({ "text": "Thanks" }).to_string(),
    );
    assert_eq!(code, 200, "{error}");
    let state = settled_on(&http, &base, &token, 1, 5);
    assert_eq!(
        state["messages"][4]["refused"],
        json!(["#1 exists, so its title is on GitHub and only the person changes it"])
    );

    call(&http, &base, &token, "POST", "/api/issues/1/explore/file");
    settled_on(&http, &base, &token, 1, 6);
    let creates = gh_calls(&sandbox)
        .iter()
        .filter(|c| c.starts_with("issue create"))
        .count();
    assert_eq!(creates, 3);

    assert_eq!(
        status(&http, &base, &token, "DELETE", "/api/issues/1/explore"),
        200
    );
    let cost = explore_cost(&sandbox);
    assert_eq!(
        (&cost["issue"], &cost["attempt"], &cost["stage"]),
        (&json!(1), &json!(1), &json!("explore"))
    );
    let transcript = sandbox.home.join("test__app/transcripts/1/1-explore.log");
    let transcript = std::fs::read_to_string(&transcript).unwrap();
    assert!(transcript.contains("Thanks"), "{transcript}");
}

#[test]
fn a_parent_left_unlabelled_is_labelled_on_the_next_filing_before_any_draft_is_filed() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([
        {
            "when": "There is no issue yet",
            "reply": actions("Plan.", json!([
                { "tool": "set_title", "title": "Plan" },
                { "tool": "add_issue", "list": "next", "title": "One", "summary": "a" },
            ]))
        },
        triaged_ready(),
    ]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    call(&http, &base, &token, "POST", "/api/explore");
    draft_settled(&http, &base, &token, "d1", 1);
    sandbox.known_label("fx: parent", false);

    call(&http, &base, &token, "POST", "/api/explore/d1/file");
    let state = draft_settled(&http, &base, &token, "d1", 2);
    let text = state["messages"][1]["text"].as_str().unwrap();
    assert!(
        text.contains("#1 is not labelled `fx: parent` yet"),
        "{text}"
    );
    assert_eq!(state["number"], 1);
    assert_eq!(state["next"].as_array().unwrap().len(), 1);
    assert_eq!(sandbox.labels(1), Vec::<String>::new());

    sandbox.known_label("fx: parent", true);
    call(&http, &base, &token, "POST", "/api/issues/1/explore/file");
    let state = settled_on(&http, &base, &token, 1, 3);
    let text = state["messages"][2]["text"].as_str().unwrap();
    assert!(text.contains("d1 is now #2"), "{text}");
    assert_eq!(sandbox.labels(1), ["fx: parent"]);
    let creates = gh_calls(&sandbox)
        .iter()
        .filter(|c| c.starts_with("issue create"))
        .count();
    assert_eq!(creates, 2);
}

#[test]
fn filing_with_no_title_creates_nothing_and_with_no_drafts_creates_only_the_parent() {
    let sandbox = Sandbox::new(json!([]));
    sandbox.script(json!([
        {
            "when": "There is no issue yet",
            "reply": actions("Outline.", json!([
                { "tool": "set_outline", "outcome": "Planned.", "decided": [] },
            ]))
        },
        {
            "when": "the parent has no title yet",
            "reply": actions("Titled.", json!([{ "tool": "set_title", "title": "Plan" }]))
        },
    ]));
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    call(&http, &base, &token, "POST", "/api/explore");
    draft_settled(&http, &base, &token, "d1", 1);

    call(&http, &base, &token, "POST", "/api/explore/d1/file");
    let state = draft_settled(&http, &base, &token, "d1", 2);
    let text = state["messages"][1]["text"].as_str().unwrap();
    assert!(text.contains("the parent has no title yet"), "{text}");
    assert_eq!(state["number"], json!(null));
    assert!(
        gh_calls(&sandbox)
            .iter()
            .all(|c| !c.starts_with("issue create"))
    );

    send(
        &http,
        &base,
        &token,
        "POST",
        "/api/explore/d1/messages",
        &json!({ "text": "Name it" }).to_string(),
    );
    draft_settled(&http, &base, &token, "d1", 4);
    call(&http, &base, &token, "POST", "/api/explore/d1/file");
    let state = draft_settled(&http, &base, &token, "d1", 5);
    assert_eq!(state["number"], 1);
    assert_eq!(sandbox.issue(1)["title"], "Plan");
    assert!(
        sandbox.issue(1)["body"]
            .as_str()
            .unwrap()
            .contains("## Outcome\nPlanned.")
    );
    let creates = gh_calls(&sandbox)
        .iter()
        .filter(|c| c.starts_with("issue create"))
        .count();
    assert_eq!(creates, 1);
}
