// A scripted ACP agent for factory's tests, speaking the wire protocol by hand so the tests also check
// factory against an agent that is not built on the same SDK.
//
// usage: fake_agent <script.json>
// The script is {"turns": [{"when": "text", "writes": [{"path", "content"}], "run": [["git", ...]],
// "commit": "msg", "permission": true, "reply": "text", "delay_ms": 0, "usage": {"inputTokens", ...},
// "model": "claude-x"}]}. A prompt plays the first unplayed turn whose `when` it contains. `usage` goes
// on the prompt's response as is, and `model` on its usage update as `_claude/model`.
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{BufRead, Write, stdin, stdout};
use std::path::PathBuf;
use std::process::Command;
use std::{env, fs, thread, time::Duration};

#[derive(Deserialize)]
struct Turn {
    when: String,
    #[serde(default)]
    writes: Vec<Write_>,
    #[serde(default)]
    run: Vec<Vec<String>>,
    commit: Option<String>,
    #[serde(default)]
    permission: bool,
    reply: String,
    #[serde(default)]
    delay_ms: u64,
    usage: Option<Value>,
    model: Option<String>,
}

#[derive(Deserialize)]
struct Write_ {
    path: String,
    content: String,
}

// Appends a line to FAKE_AGENT_LOG, so a test can see how factory set the session up.
fn note(line: &str) {
    if let Some(path) = env::var_os("FAKE_AGENT_LOG") {
        let mut file = fs::File::options()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        writeln!(file, "{line}").unwrap();
    }
}

fn send(message: Value) {
    let mut out = stdout().lock();
    writeln!(out, "{message}").unwrap();
    out.flush().unwrap();
}

fn main() {
    let script = env::args().nth(1).expect("usage: fake_agent <script.json>");
    let turns: Vec<Turn> = serde_json::from_value(
        serde_json::from_str::<Value>(&fs::read_to_string(&script).unwrap()).unwrap()["turns"]
            .take(),
    )
    .unwrap();
    // Each bot is a new process, so the turns already played are kept beside the script.
    let record = PathBuf::from(format!("{script}.played"));
    let mut played = vec![false; turns.len()];
    for i in fs::read_to_string(&record).unwrap_or_default().lines() {
        if let Ok(i) = i.parse::<usize>() {
            played[i] = true;
        }
    }
    // The models this agent offers, as FAKE_AGENT_MODELS lists them.
    let offered: Vec<String> = env::var("FAKE_AGENT_MODELS")
        .unwrap_or_else(|_| "haiku,sonnet,opus".into())
        .split(',')
        .map(String::from)
        .collect();
    let mut cwd = PathBuf::new();
    let (mut mode, mut model) = ("plan".to_string(), "sonnet".to_string());
    let mut lines = stdin().lock().lines();
    while let Some(Ok(line)) = lines.next() {
        let message: Value = serde_json::from_str(&line).unwrap();
        let (Some(id), Some(method)) = (message.get("id").cloned(), message["method"].as_str())
        else {
            continue;
        };
        let result = match method {
            "initialize" => json!({ "protocolVersion": 1, "agentCapabilities": {} }),
            "session/new" => {
                cwd = PathBuf::from(message["params"]["cwd"].as_str().unwrap());
                note(&format!("meta {}", message["params"]["_meta"]));
                json!({
                    "sessionId": "s1",
                    "modes": { "currentModeId": "plan", "availableModes": [
                        { "id": "default", "name": "Default" }, { "id": "plan", "name": "Plan" }
                    ]},
                    "configOptions": [{
                        "id": "model", "name": "Model", "category": "model", "type": "select",
                        "currentValue": offered[0],
                        "options": offered.iter().map(|m| json!({ "value": m, "name": m })).collect::<Vec<_>>()
                    }]
                })
            }
            "session/set_mode" => {
                mode = message["params"]["modeId"].as_str().unwrap().into();
                json!({})
            }
            "session/set_config_option" => {
                model = message["params"]["value"].as_str().unwrap().into();
                json!({ "configOptions": [] })
            }
            "session/prompt" => {
                let text = message["params"]["prompt"][0]["text"]
                    .as_str()
                    .unwrap_or("");
                note(&format!(
                    "{mode} {model} {}",
                    text.lines().next().unwrap_or("")
                ));
                let index = turns
                    .iter()
                    .enumerate()
                    .position(|(i, t)| !played[i] && text.contains(&t.when));
                let turn = index.map(|i| &turns[i]);
                let reply = match index {
                    None => "The script has no turn for this prompt.".to_string(),
                    Some(i) => {
                        played[i] = true;
                        let mut file = fs::File::options()
                            .create(true)
                            .append(true)
                            .open(&record)
                            .unwrap();
                        writeln!(file, "{i}").unwrap();
                        play(&turns[i], &cwd, &mut lines)
                    }
                };
                send(
                    json!({ "jsonrpc": "2.0", "method": "session/update", "params": {
                        "sessionId": "s1",
                        "update": { "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": reply } }
                    }}),
                );
                let mut usage = json!({ "sessionUpdate": "usage_update", "used": 10, "size": 1000, "cost": { "amount": 0.25, "currency": "USD" } });
                if let Some(model) = turn.and_then(|t| t.model.as_ref()) {
                    usage["_meta"] = json!({ "_claude/model": model });
                }
                send(
                    json!({ "jsonrpc": "2.0", "method": "session/update", "params": {
                        "sessionId": "s1", "update": usage
                    }}),
                );
                let mut response = json!({ "stopReason": "end_turn" });
                if let Some(tokens) = turn.and_then(|t| t.usage.clone()) {
                    response["usage"] = tokens;
                }
                response
            }
            _ => {
                send(
                    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": "not found" } }),
                );
                continue;
            }
        };
        send(json!({ "jsonrpc": "2.0", "id": id, "result": result }));
    }
}

fn play(
    turn: &Turn,
    cwd: &PathBuf,
    lines: &mut impl Iterator<Item = std::io::Result<String>>,
) -> String {
    thread::sleep(Duration::from_millis(turn.delay_ms));
    if turn.permission {
        send(
            json!({ "jsonrpc": "2.0", "id": "perm", "method": "session/request_permission", "params": {
                "sessionId": "s1",
                "toolCall": { "toolCallId": "t1", "title": "Write files", "kind": "edit", "status": "pending" },
                "options": [
                    { "optionId": "no", "name": "Reject", "kind": "reject_once" },
                    { "optionId": "yes", "name": "Allow", "kind": "allow_once" }
                ]
            }}),
        );
        let answer: Value = serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
        if answer["result"]["outcome"]["optionId"] != "yes" {
            return format!("permission refused: {answer}");
        }
    }
    for write in &turn.writes {
        let target = cwd.join(&write.path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, &write.content).unwrap();
    }
    for args in &turn.run {
        assert!(
            Command::new(&args[0])
                .args(&args[1..])
                .current_dir(cwd)
                .status()
                .unwrap()
                .success(),
            "{args:?}"
        );
    }
    if let Some(message) = &turn.commit {
        let git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .arg("-C")
                    .arg(cwd)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            )
        };
        git(&["add", "-A"]);
        // A rerun of a step that already committed has nothing new, as a real agent would find.
        let staged = Command::new("git")
            .arg("-C")
            .arg(cwd)
            .args(["diff", "--cached", "--quiet"])
            .status()
            .unwrap();
        if !staged.success() {
            git(&["commit", "-q", "-m", message]);
        }
    }
    turn.reply.clone()
}
