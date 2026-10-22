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

#[test]
fn serves_the_page_behind_a_token_and_stops_on_ctrl_c() {
    let sandbox = Sandbox::new(json!([]));
    let mut fx = sandbox.spawn(&["ui", "--no-open", "--port", "0"]);
    let mut url = String::new();
    BufReader::new(fx.stdout.take().unwrap())
        .read_line(&mut url)
        .unwrap();
    let url = url.trim().to_string();
    let (base, token) = url.split_once("/?t=").expect(&url);
    assert!(base.starts_with("http://127.0.0.1:"), "{url}");
    assert_eq!(token.len(), 32, "{url}");

    let http = agent();
    let mut page = http.get(&url).call().unwrap();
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
            .header("X-Fx-Token", token)
            .call()
            .unwrap()
            .status(),
        404
    );
    let mut project = http
        .get(&format!("{base}/api/project"))
        .header("X-Fx-Token", token)
        .call()
        .unwrap();
    assert_eq!(project.status(), 200);
    assert_eq!(
        project.body_mut().read_json::<serde_json::Value>().unwrap()["repo"],
        "test/app"
    );
    assert_eq!(
        http.get(&format!("{base}/nope?t={token}"))
            .call()
            .unwrap()
            .status(),
        404
    );

    unsafe { libc::kill(fx.id() as i32, libc::SIGINT) };
    let status = fx.wait().unwrap();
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
