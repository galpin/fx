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

// Starts `fx ui` and reads its address: the running process, the base URL and the token.
fn ui(sandbox: &Sandbox) -> (sandbox::Running, String, String) {
    let mut fx = sandbox.spawn(&["ui", "--no-open", "--port", "0"]);
    let mut url = String::new();
    BufReader::new(fx.0.stdout.take().unwrap())
        .read_line(&mut url)
        .unwrap();
    let (base, token) = url.trim().split_once("/?t=").expect(&url);
    (fx, base.to_string(), token.to_string())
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
    std::fs::write(
        sandbox.home.join("events.jsonl"),
        "{\"at\":1,\"project\":\"test/app\",\"issue\":12,\"type\":\"started\",\"branch\":\"fx/12-x\",\"base\":\"main\",\"yolo\":false}\n",
    )
    .unwrap();
    let (_fx, base, token) = ui(&sandbox);
    let http = agent();
    let call = |method: &str, path: &str| {
        let request = match method {
            "POST" => http
                .post(&format!("{base}{path}"))
                .header("X-Fx-Token", &token)
                .send_empty(),
            "DELETE" => http
                .delete(&format!("{base}{path}"))
                .header("X-Fx-Token", &token)
                .call(),
            _ => http
                .get(&format!("{base}{path}"))
                .header("X-Fx-Token", &token)
                .call(),
        };
        let mut response = request.unwrap();
        let body = response
            .body_mut()
            .read_json::<serde_json::Value>()
            .unwrap();
        (response.status().as_u16(), body)
    };

    let (_, issues) = call("GET", "/api/issues");
    assert_eq!(issues["repo"], "test/app");
    let numbers: Vec<u64> = issues["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["number"].as_u64().unwrap())
        .collect();
    assert_eq!(numbers, [18, 12, 21, 15]);
    let twelve = &issues["issues"][1];
    assert_eq!(twelve["standing"], "in_flight");
    assert_eq!(twelve["live"], true);
    assert_eq!(issues["issues"][2]["phase"], "queued");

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
    let mut socket = std::net::TcpStream::connect(base.trim_start_matches("http://")).unwrap();
    std::io::Write::write_all(
        &mut socket,
        format!("GET /api/events?t={token} HTTP/1.1\r\nHost: fx\r\n\r\n").as_bytes(),
    )
    .unwrap();
    let mut lines = BufReader::new(socket).lines();
    let mut next_data = || loop {
        let line = lines.next().unwrap().unwrap();
        if let Some(data) = line.strip_prefix("data: ") {
            return serde_json::from_str::<serde_json::Value>(data).unwrap();
        }
    };
    assert_eq!(next_data()["issue"], 1);
    let mut file = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
    std::io::Write::write_all(
        &mut file,
        (line("other/app", 3) + &line("test/app", 4)).as_bytes(),
    )
    .unwrap();
    assert_eq!(next_data()["issue"], 4);
}
