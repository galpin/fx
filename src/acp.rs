use crate::log::Tokens;
use crate::out;
use crate::settings::Agent;
use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::schema::v1::{
    CancelNotification, ContentBlock, ContentChunk, InitializeRequest, NewSessionRequest,
    PermissionOptionKind, PromptRequest, RequestPermissionOutcome, RequestPermissionRequest,
    RequestPermissionResponse, SelectedPermissionOutcome, SessionConfigKind, SessionConfigOption,
    SessionConfigOptionCategory, SessionConfigSelectOption, SessionConfigSelectOptions,
    SessionNotification, SessionUpdate, SetSessionConfigOptionRequest, SetSessionModeRequest,
    StopReason, ToolCallContent, ToolCallStatus, ToolKind, Usage,
};
use agent_client_protocol::util::{MatchDispatch, internal_error};
use agent_client_protocol::{AcpAgent, Client, LineDirection, SessionMessage};
use anyhow::{Result, anyhow};
use std::collections::BTreeMap;
use std::fmt;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Default)]
pub struct Reply {
    pub text: String,
    pub cost: f64,
    pub tokens: Option<Tokens>,
    pub model_id: Option<String>,
    // Set when the turn ended for any reason other than end_turn.
    pub stopped: Option<String>,
}

// The agent could not be started, or does not offer the model: the next in the tier may be.
#[derive(Debug)]
pub struct Unavailable(pub String);

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for Unavailable {}

// Runs one ACP session in `cwd`: prompts with `first`, then with whatever `next` returns for each
// reply, until it returns None or a turn does not end normally. Everything the agent does goes to
// `transcript`, and `on_tool` hears the title of each tool the agent runs. A Ctrl-C cancels the turn.
#[allow(clippy::too_many_arguments)]
pub fn converse(
    agent: &Agent,
    model: &str,
    cwd: &Path,
    transcript: &Path,
    first: String,
    read_only: bool,
    on_tool: Option<&dyn Fn(&str)>,
    mut next: impl FnMut(&Reply) -> Option<String>,
) -> Result<Reply> {
    let command = &agent.command;
    let log = Arc::new(Mutex::new(
        File::options().create(true).append(true).open(transcript)?,
    ));
    let stderr_log = log.clone();
    let process = agent_process(agent)?.with_debug(move |line, direction| {
        if matches!(direction, LineDirection::Stderr) {
            let _ = writeln!(stderr_log.lock().unwrap(), "stderr: {line}");
        }
    });
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    // Whether the agent got as far as a prompt; anything that fails before is unavailability.
    let prompted = AtomicBool::new(false);
    let missing = AtomicBool::new(false);
    let reply = runtime
        .block_on(Client.builder().connect_with(process, async |cx| {
            cx.send_request(InitializeRequest::new(ProtocolVersion::V1))
                .block_task()
                .await?;
            cx.build_session_from(NewSessionRequest::new(cwd).meta(agent.meta.clone()))
                .block_task()
                .run_until(async |mut session| {
                    let id = session.session_id().clone();
                    if let Some(mode) = &agent.mode
                        && session.modes().is_some_and(|m| {
                            m.available_modes.iter().any(|a| a.id.to_string() == *mode)
                        })
                    {
                        session
                            .connection()
                            .send_request(SetSessionModeRequest::new(id.clone(), mode.clone()))
                            .block_task()
                            .await?;
                    }
                    let model_option = session
                        .config_options()
                        .and_then(|options| options.iter().find(|o| offers_model(o, model)))
                        .map(|o| o.id.clone());
                    let Some(config) = model_option else {
                        missing.store(true, Ordering::SeqCst);
                        return Ok(Reply::default());
                    };
                    session
                        .connection()
                        .send_request(SetSessionConfigOptionRequest::new(
                            id.clone(),
                            config,
                            model,
                        ))
                        .block_task()
                        .await?;
                    let _ = writeln!(log.lock().unwrap(), "model: {model}");
                    prompted.store(true, Ordering::SeqCst);
                    let mut prompt = first;
                    let mut reply = Reply::default();
                    let mut tools = Tools::default();
                    let mut cancelled = false;
                    loop {
                        let _ = writeln!(log.lock().unwrap(), "\n>>> prompt\n{prompt}\n<<<");
                        // Sent by hand rather than with `send_prompt`, which drops the response's usage.
                        let (respond, mut response) = tokio::sync::oneshot::channel();
                        session
                            .connection()
                            .send_request(PromptRequest::new(id.clone(), vec![prompt.into()]))
                            .on_receiving_result(async move |result| {
                                let _ = respond.send(result);
                                Ok(())
                            })?;
                        reply.text.clear();
                        loop {
                            // Biased, so the turn's updates, queued before its response, are read first.
                            let message = tokio::select! {
                                biased;
                                message = session.read_update() => message?,
                                result = &mut response => {
                                    let ended = result.map_err(internal_error)??;
                                    if ended.stop_reason != StopReason::EndTurn {
                                        reply.stopped = Some(format!("{:?}", ended.stop_reason));
                                    }
                                    reply.tokens = add(reply.tokens, ended.usage);
                                    break;
                                }
                                () = interrupt(), if !cancelled => {
                                    cancelled = true;
                                    session
                                        .connection()
                                        .send_notification(CancelNotification::new(id.clone()))?;
                                    continue;
                                }
                                // An agent that ignores the cancel is left behind.
                                () = tokio::time::sleep(Duration::from_secs(5)), if cancelled => break,
                            };
                            if let SessionMessage::SessionMessage(dispatch) = message {
                                MatchDispatch::new(dispatch)
                                    .if_request(
                                        async |request: RequestPermissionRequest, responder| {
                                            responder.respond(permit(&request, read_only))
                                        },
                                    )
                                    .await
                                    .if_notification(async |n: SessionNotification| {
                                        record(&mut reply, &mut tools, n.update, &log, on_tool);
                                        Ok(())
                                    })
                                    .await
                                    .otherwise_ignore()?
                            }
                        }
                        if reply.stopped.is_some() || cancelled {
                            reply.stopped.get_or_insert_with(|| "Cancelled".into());
                            return Ok(reply);
                        }
                        match next(&reply) {
                            Some(again) => prompt = again,
                            None => return Ok(reply),
                        }
                    }
                })
                .await
        }))
        .map_err(|e| anyhow!("agent `{command}`: {e}"));
    if missing.load(Ordering::SeqCst) {
        return Err(Unavailable(format!("`{command}` does not offer the model `{model}`")).into());
    }
    match reply {
        Err(e) if !prompted.load(Ordering::SeqCst) => Err(Unavailable(format!("{e:#}")).into()),
        reply => reply,
    }
}

// The agent's command, with its `env` set on top of factory's own environment.
fn agent_process(agent: &Agent) -> Result<AcpAgent> {
    let command = &agent.command;
    let config = AcpAgent::from_str(command)
        .map_err(|e| anyhow!("agent command `{command}`: {e}"))?
        .into_config()
        .envs(&agent.env);
    Ok(AcpAgent::new(config))
}

async fn interrupt() {
    while !out::interrupted() {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

// The tools a session called, by id, and the one the transcript last wrote about, so a tool's
// output that arrives after something else is written under its title again.
#[derive(Default)]
struct Tools {
    titles: BTreeMap<String, String>,
    last: String,
}

fn record(
    reply: &mut Reply,
    tools: &mut Tools,
    update: SessionUpdate,
    log: &Mutex<File>,
    on_tool: Option<&dyn Fn(&str)>,
) {
    let heard = |title: &str| {
        if let Some(f) = on_tool {
            f(title);
        }
    };
    let mut log = log.lock().unwrap();
    match update {
        SessionUpdate::AgentMessageChunk(ContentChunk {
            content: ContentBlock::Text(chunk),
            ..
        }) => {
            reply.text.push_str(&chunk.text);
            tools.last.clear();
            let _ = write!(log, "{}", chunk.text);
        }
        SessionUpdate::ToolCall(call) => {
            let id = call.tool_call_id.0.to_string();
            let _ = writeln!(log, "\n· {}", call.title);
            heard(&call.title);
            tools.titles.insert(id.clone(), call.title);
            tools.last = id;
            if let Some(output) = output(&call.status, &call.content, call.raw_output.as_ref()) {
                let _ = write!(log, "{output}");
            }
        }
        SessionUpdate::ToolCallUpdate(update) => {
            let id = update.tool_call_id.0.to_string();
            let fields = update.fields;
            if let Some(title) = fields.title {
                heard(&title);
                tools.titles.insert(id.clone(), title);
            }
            let Some(status) = fields.status else { return };
            let content = fields.content.unwrap_or_default();
            if let Some(output) = output(&status, &content, fields.raw_output.as_ref()) {
                if tools.last != id {
                    let title = tools.titles.get(&id).map_or("tool", String::as_str);
                    let _ = writeln!(log, "\n· {title}");
                }
                let _ = write!(log, "{output}");
                tools.last = id;
            }
        }
        // A running total, not a delta.
        SessionUpdate::UsageUpdate(usage) => {
            if let Some(total) = usage.cost {
                reply.cost = total.amount;
            }
            let model = usage.meta.as_ref().and_then(|m| m.get("_claude/model"));
            if let Some(model) = model.and_then(|m| m.as_str()) {
                reply.model_id = Some(model.into());
            }
        }
        _ => {}
    }
}

// A turn's usage is its own, not the session's, so the attempt's is the sum. A turn that reports
// none adds nothing, and an attempt none of whose turns report any has no tokens at all.
fn add(total: Option<Tokens>, turn: Option<Usage>) -> Option<Tokens> {
    let Some(turn) = turn else { return total };
    let total = total.unwrap_or_default();
    Some(Tokens {
        input: total.input + turn.input_tokens,
        output: total.output + turn.output_tokens,
        cache_read: total.cache_read + turn.cached_read_tokens.unwrap_or(0),
        cache_write: total.cache_write + turn.cached_write_tokens.unwrap_or(0),
    })
}

// What a finished tool call returned, as transcript lines marked `┊ `.
fn output(
    status: &ToolCallStatus,
    content: &[ToolCallContent],
    raw: Option<&serde_json::Value>,
) -> Option<String> {
    // shortcut: a tool's output is cut at 200 lines; raise it if transcripts need more.
    const MOST: usize = 200;
    let failed = matches!(status, ToolCallStatus::Failed);
    if !failed && !matches!(status, ToolCallStatus::Completed) {
        return None;
    }
    let mut text: Vec<String> = content
        .iter()
        .filter_map(|c| match c {
            ToolCallContent::Content(c) => match &c.content {
                ContentBlock::Text(t) => Some(t.text.clone()),
                _ => None,
            },
            ToolCallContent::Diff(d) => {
                let old = d
                    .old_text
                    .as_deref()
                    .unwrap_or("")
                    .lines()
                    .map(|l| format!("- {l}"));
                let new = d.new_text.lines().map(|l| format!("+ {l}"));
                let lines: Vec<String> = old.chain(new).collect();
                Some(format!("{}\n{}", d.path.display(), lines.join("\n")))
            }
            _ => None,
        })
        .collect();
    if text.is_empty() {
        text.extend(raw.map(|v| match v {
            serde_json::Value::String(s) => s.clone(),
            v => v.to_string(),
        }));
    }
    if failed {
        text.insert(0, "failed".into());
    }
    let lines: Vec<&str> = text.iter().flat_map(|t| t.lines()).collect();
    if lines.iter().all(|l| l.trim().is_empty()) {
        return None;
    }
    let mut out: String = lines
        .iter()
        .take(MOST)
        .map(|l| format!("┊ {l}\n"))
        .collect();
    if lines.len() > MOST {
        out.push_str(&format!("┊ … {} more lines\n", lines.len() - MOST));
    }
    Some(out)
}

// A select option that looks like the model picker and offers the wanted model.
fn offers_model(option: &SessionConfigOption, wanted: &str) -> bool {
    let SessionConfigKind::Select(select) = &option.kind else {
        return false;
    };
    let is_model = matches!(option.category, Some(SessionConfigOptionCategory::Model))
        || option.id.to_string().to_lowercase().contains("model");
    let offered = |choices: &[SessionConfigSelectOption]| {
        choices.iter().any(|c| c.value.to_string() == wanted)
    };
    is_model
        && match &select.options {
            SessionConfigSelectOptions::Ungrouped(choices) => offered(choices),
            SessionConfigSelectOptions::Grouped(groups) => {
                groups.iter().any(|g| offered(&g.options))
            }
            _ => false,
        }
}

// Bots work unattended, so every permission is granted, except anything but reading for a
// read-only bot.
fn permit(request: &RequestPermissionRequest, read_only: bool) -> RequestPermissionResponse {
    let reads = matches!(
        request.tool_call.fields.kind,
        Some(ToolKind::Read | ToolKind::Search | ToolKind::Think | ToolKind::Fetch)
    );
    let allow = request
        .options
        .iter()
        .filter(|_| reads || !read_only)
        .find(|o| {
            matches!(
                o.kind,
                PermissionOptionKind::AllowOnce | PermissionOptionKind::AllowAlways
            )
        });
    RequestPermissionResponse::new(match allow {
        Some(option) => RequestPermissionOutcome::Selected(SelectedPermissionOutcome::new(
            option.option_id.clone(),
        )),
        None => RequestPermissionOutcome::Cancelled,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_client_protocol::schema::v1::{Content, Diff};
    use serde_json::{Map, json};
    use std::fs;

    #[test]
    fn marks_a_finished_tools_output() {
        let content = [
            ToolCallContent::Content(Content::new("one\ntwo")),
            ToolCallContent::Diff(Diff::new("src/a.rs", "new")),
        ];
        assert_eq!(
            output(&ToolCallStatus::Completed, &content, None).unwrap(),
            "┊ one\n┊ two\n┊ src/a.rs\n┊ + new\n"
        );
        assert_eq!(
            output(&ToolCallStatus::Failed, &[], Some(&json!("boom"))).unwrap(),
            "┊ failed\n┊ boom\n"
        );
        assert!(output(&ToolCallStatus::InProgress, &content, None).is_none());
    }

    #[test]
    fn the_hook_hears_each_tools_title() {
        let path = std::env::temp_dir().join(format!("fx-acp-hook-{}.log", std::process::id()));
        let log = Mutex::new(File::create(&path).unwrap());
        let heard = Mutex::new(Vec::new());
        let hook = |title: &str| heard.lock().unwrap().push(title.to_string());
        let (mut reply, mut tools) = (Reply::default(), Tools::default());
        let call: SessionUpdate = serde_json::from_value(json!({
            "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Read drive.rs"
        }))
        .unwrap();
        let retitled: SessionUpdate = serde_json::from_value(json!({
            "sessionUpdate": "tool_call_update", "toolCallId": "t1", "title": "Read drive.rs (1-80)"
        }))
        .unwrap();
        record(&mut reply, &mut tools, call, &log, Some(&hook));
        record(&mut reply, &mut tools, retitled, &log, Some(&hook));
        assert_eq!(
            *heard.lock().unwrap(),
            ["Read drive.rs", "Read drive.rs (1-80)"]
        );
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn the_env_is_set_on_the_agent_process() {
        let agent = Agent {
            command: "NAME=command agent acp".into(),
            mode: None,
            meta: Map::new(),
            env: BTreeMap::from([("NAME".into(), "env".into()), ("OTHER".into(), "1".into())]),
        };
        let config = agent_process(&agent).unwrap().into_config();
        assert_eq!(config.environment()["NAME"], "env");
        assert_eq!(config.environment()["OTHER"], "1");
    }

    #[test]
    fn a_started_agent_sees_its_env() {
        let dir = std::env::temp_dir().join(format!("fx-acp-env-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let seen = dir.join("env.txt");
        let agent = Agent {
            command: format!("sh -c 'env > {}'", seen.display()),
            mode: None,
            meta: Map::new(),
            env: BTreeMap::from([("FX_AGENT_ENV".into(), "box".into())]),
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        // The agent exits without answering, so the request fails once it is gone and its file is written.
        let _ = runtime.block_on(Client.builder().connect_with(
            agent_process(&agent).unwrap(),
            async |cx| {
                cx.send_request(InitializeRequest::new(ProtocolVersion::V1))
                    .block_task()
                    .await
                    .map(drop)
            },
        ));
        let env = fs::read_to_string(&seen).unwrap();
        assert!(env.lines().any(|line| line == "FX_AGENT_ENV=box"));
        fs::remove_dir_all(dir).unwrap();
    }
}
