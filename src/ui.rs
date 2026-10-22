use crate::log::Record;
use crate::{Ctx, api, out};
use anyhow::{Result, anyhow};
use rust_embed::RustEmbed;
use std::fs::File;
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tiny_http::{Header, Request, Response, Server, StatusCode};

#[derive(RustEmbed)]
#[folder = "ui/dist/"]
struct Assets;

const HISTORY: usize = 50;
const KEEPALIVE: Duration = Duration::from_secs(15);
const PAD: usize = 8192;

pub fn serve(ctx: &Ctx, port: u16, no_open: bool) -> Result<()> {
    let server = Server::http(("127.0.0.1", port))
        .map_err(|e| anyhow!("cannot listen on port {port}: {e}; try another with --port"))?;
    let port = server.server_addr().to_ip().map_or(port, |a| a.port());
    let token = token()?;
    let url = format!("http://127.0.0.1:{port}/?t={token}");
    println!("{url}");
    if !no_open && let Err(e) = open::that(&url) {
        out::failed(&format!(
            "could not open a browser: {e}; open the address yourself"
        ));
    }
    std::thread::scope(|scope| {
        while !out::interrupted() {
            if let Some(request) = server.recv_timeout(Duration::from_millis(200))? {
                scope.spawn(|| respond(ctx, request, &token));
            }
        }
        Ok(())
    })
}

fn token() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn respond(ctx: &Ctx, request: Request, token: &str) {
    let (path, query) = request.url().split_once('?').unwrap_or((request.url(), ""));
    let in_query = query.split('&').any(|p| p == format!("t={token}"));
    let in_header = request
        .headers()
        .iter()
        .any(|h| h.field.equiv("X-Fx-Token") && h.value == token);
    let response = match path {
        "/" if !in_query => reply(
            401,
            "text/plain",
            b"Open the address fx printed; it carries the token.".to_vec(),
        ),
        "/" => file("index.html"),
        p if p.starts_with("/assets/") => file(&p[1..]),
        // EventSource cannot send headers, so the stream alone takes the token from the query.
        "/api/events" if in_query || in_header => events(ctx),
        p if p.starts_with("/api/") && !in_header => status(401),
        p if p.starts_with("/api/") => match api::handle(ctx, request.method(), p) {
            Ok(Some(value)) => json(&value),
            Ok(None) => status(404),
            Err(e) => json(&serde_json::json!({ "error": format!("{e:#}") })).with_status_code(500),
        },
        _ => status(404),
    };
    // The client may have gone away; nothing to do about it.
    let _ = request.respond(response);
}

type Reply = Response<Box<dyn Read + Send>>;

fn reply(code: u16, content_type: &str, body: Vec<u8>) -> Reply {
    let length = body.len();
    Response::new(
        StatusCode(code),
        vec![header("Content-Type", content_type)],
        Box::new(Cursor::new(body)),
        Some(length),
        None,
    )
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).expect("a valid header")
}

fn status(code: u16) -> Reply {
    reply(code, "text/plain", Vec::new())
}

fn json(value: &impl serde::Serialize) -> Reply {
    let body = serde_json::to_vec(value).expect("a value that serialises");
    reply(200, "application/json", body)
}

fn file(path: &str) -> Reply {
    let Some(asset) = Assets::get(path) else {
        return status(404);
    };
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    reply(200, mime.as_ref(), asset.data.into_owned())
}

fn events(ctx: &Ctx) -> Reply {
    let tail = Tail::new(ctx.log.path().to_path_buf(), ctx.log.project().to_string());
    let headers = vec![
        header("Content-Type", "text/event-stream"),
        header("Cache-Control", "no-cache"),
    ];
    Response::new(StatusCode(200), headers, Box::new(tail), None, None)
}

// The project's records as Server-Sent Events: the last few, then each one appended to the log.
struct Tail {
    path: PathBuf,
    project: String,
    offset: u64,
    pending: Vec<u8>,
    sent: Instant,
}

impl Tail {
    fn new(path: PathBuf, project: String) -> Self {
        let mut tail = Tail {
            path,
            project,
            offset: 0,
            pending: Vec::new(),
            sent: Instant::now(),
        };
        let lines = tail.fresh().unwrap_or_default();
        let skip = lines.len().saturating_sub(HISTORY);
        tail.pending = format(&lines[skip..]);
        tail
    }

    // The whole lines appended since the last read that belong to this project.
    fn fresh(&mut self) -> io::Result<Vec<String>> {
        let mut file = match File::open(&self.path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        file.lock_shared()?;
        file.seek(SeekFrom::Start(self.offset))?;
        let mut text = String::new();
        file.read_to_string(&mut text)?;
        let whole = text.rfind('\n').map_or("", |end| &text[..=end]);
        self.offset += whole.len() as u64;
        Ok(whole
            .lines()
            .filter(|line| {
                serde_json::from_str::<Record>(line).is_ok_and(|r| r.project == self.project)
            })
            .map(String::from)
            .collect())
    }
}

fn format(lines: &[String]) -> Vec<u8> {
    let mut out: Vec<u8> = lines
        .iter()
        .flat_map(|line| format!("data: {line}\n\n").into_bytes())
        .collect();
    // shortcut: tiny_http's chunked writer holds 8 KiB before sending, so each batch is padded
    // past it with a comment the browser ignores; swap the writer if the stream gets chatty.
    if !out.is_empty() {
        out.extend(format!(":{}\n\n", " ".repeat(PAD)).into_bytes());
    }
    out
}

impl Read for Tail {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        while self.pending.is_empty() {
            if out::interrupted() {
                return Ok(0);
            }
            self.pending = format(&self.fresh()?);
            if self.pending.is_empty() {
                if self.sent.elapsed() < KEEPALIVE {
                    std::thread::sleep(Duration::from_millis(300));
                    continue;
                }
                self.pending = format!(": ping{}\n\n", " ".repeat(PAD)).into_bytes();
            }
            self.sent = Instant::now();
        }
        let n = buf.len().min(self.pending.len());
        buf[..n].copy_from_slice(&self.pending[..n]);
        self.pending.drain(..n);
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_hex_and_differ() {
        let (a, b) = (token().unwrap(), token().unwrap());
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }
}
