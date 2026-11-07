use crate::log::Record;
use crate::shell::{Out, PROJECT, Shells};
use crate::{Ctx, api, drive, explore, issues, log, out};
use anyhow::{Result, anyhow, bail};
use rust_embed::RustEmbed;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tiny_http::{Header, Request, Response, Server, StatusCode};

#[derive(RustEmbed)]
#[folder = "ui/dist/"]
struct Assets;

const HISTORY: usize = 50;
const KEEPALIVE: Duration = Duration::from_secs(15);
const PAD: usize = 8192;
const FILL: Duration = Duration::from_secs(60);

pub fn serve(ctx: Ctx, port: u16, no_open: bool) -> Result<()> {
    let server = Server::http(("127.0.0.1", port))
        .map_err(|e| anyhow!("cannot listen on port {port}: {e}; try another with --port"))?;
    let port = server.server_addr().to_ip().map_or(port, |a| a.port());
    let token = Arc::new(token()?);
    let url = format!("http://127.0.0.1:{port}/?t={token}");
    println!("{url}");
    if !no_open && let Err(e) = open::that(&url) {
        out::failed(&format!(
            "could not open a browser: {e}; open the address yourself"
        ));
    }
    // Stdin is a terminal, but the person is in the browser, so stops must not prompt.
    out::never_ask();
    let driver = Arc::new(Driver::new(ctx));
    let mut filled: Option<Instant> = None;
    while !out::interrupted() {
        if let Some(request) = server.recv_timeout(Duration::from_millis(200))? {
            let (driver, token) = (driver.clone(), token.clone());
            std::thread::spawn(move || respond(&driver, request, &token));
        }
        if filled.is_none_or(|at| at.elapsed() >= FILL) {
            let driver = driver.clone();
            std::thread::spawn(move || {
                driver.shells.prune();
                driver.fill();
            });
            filled = Some(Instant::now());
        }
    }
    driver.shells.close_all();
    driver.join();
    Ok(())
}

fn token() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

pub struct Driver {
    pub ctx: Ctx,
    limit: AtomicUsize,
    threads: Mutex<HashMap<u64, JoinHandle<()>>>,
    // Kept after a failed start, so the issue is not tried again every minute.
    started: Mutex<HashSet<u64>>,
    filling: Mutex<()>,
    pub shells: Shells,
    // The open Explore sessions, by issue or draft key, and the threads that run every session
    // started. The last draft key given out, so none is reused while fx ui runs.
    pub explores: Mutex<HashMap<explore::Key, Arc<explore::Session>>>,
    pub drafts: AtomicU32,
    explorers: Mutex<Vec<JoinHandle<()>>>,
}

impl Driver {
    fn new(ctx: Ctx) -> Self {
        Driver {
            limit: AtomicUsize::new(ctx.settings.settings.limit as usize),
            ctx,
            threads: Mutex::new(HashMap::new()),
            started: Mutex::new(HashSet::new()),
            filling: Mutex::new(()),
            shells: Shells::default(),
            explores: Mutex::new(HashMap::new()),
            drafts: AtomicU32::new(0),
            explorers: Mutex::new(Vec::new()),
        }
    }

    pub fn limit(&self) -> usize {
        self.limit.load(Ordering::SeqCst)
    }

    // A queue write forgets a failed start, so the issue gets another try.
    pub fn requeue(self: &Arc<Self>, number: u64) {
        self.started
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&number);
        self.fill();
    }

    pub fn set_limit(self: &Arc<Self>, limit: usize) {
        self.limit.store(limit.max(1), Ordering::SeqCst);
        self.fill();
    }

    pub fn running(&self) -> Vec<u64> {
        let mut threads = self.threads.lock().unwrap_or_else(|e| e.into_inner());
        threads.retain(|_, thread| !thread.is_finished());
        threads.keys().copied().collect()
    }

    pub fn driving(&self, number: u64) -> bool {
        self.running().contains(&number) || self.ctx.project.driven(number)
    }

    pub fn start(self: &Arc<Self>, number: u64) -> Result<()> {
        self.run(number, move |ctx| {
            drive::go(ctx, number, false, false, false, false)
        })
    }

    pub fn run(
        self: &Arc<Self>,
        number: u64,
        job: impl FnOnce(&Ctx) -> Result<()> + Send + 'static,
    ) -> Result<()> {
        // One guard from the check to the insert, so two requests cannot start the same issue.
        let mut threads = self.threads.lock().unwrap_or_else(|e| e.into_inner());
        threads.retain(|_, thread| !thread.is_finished());
        if threads.contains_key(&number) || self.ctx.project.driven(number) {
            bail!("a process already drives #{number}");
        }
        self.started
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(number);
        let driver = self.clone();
        let thread = std::thread::spawn(move || {
            let result = out::with_issue(number, || job(&driver.ctx));
            match result {
                Ok(()) => {
                    driver
                        .started
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .remove(&number);
                }
                Err(e) if !out::interrupted() => out::failed(&format!("#{number}: {e:#}")),
                Err(_) => {}
            }
            driver
                .threads
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&number);
            driver.fill();
        });
        threads.insert(number, thread);
        Ok(())
    }

    pub fn fill(self: &Arc<Self>) {
        let _one_at_a_time = self.filling.lock().unwrap_or_else(|e| e.into_inner());
        let room = self.limit().saturating_sub(self.running().len());
        if room == 0 || out::interrupted() {
            return;
        }
        let issues = match self.ctx.gh.list("open") {
            Ok(issues) => issues,
            Err(e) => {
                out::failed(&format!("could not read the queue: {e:#}"));
                return;
            }
        };
        let started = self
            .started
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let live: HashSet<u64> = match issues::events_by_issue(&self.ctx) {
            Ok(by_issue) => by_issue
                .into_iter()
                .filter(|(_, events)| log::live(events))
                .map(|(issue, _)| issue)
                .collect(),
            Err(e) => {
                out::failed(&format!("could not read the log: {e:#}"));
                return;
            }
        };
        let mut queued: Vec<u64> = issues
            .iter()
            .filter(|i| i.phase() == Some(crate::gh::Phase::Queued))
            .filter(|i| !started.contains(&i.number) && !live.contains(&i.number))
            .map(|i| i.number)
            .collect();
        queued.sort_unstable();
        for number in queued.into_iter().take(room) {
            if let Err(e) = self.start(number) {
                out::failed(&format!("#{number}: {e:#}"));
            }
        }
    }

    pub fn explored(&self, thread: JoinHandle<()>) {
        let mut explorers = self.explorers.lock().unwrap_or_else(|e| e.into_inner());
        explorers.retain(|thread| !thread.is_finished());
        explorers.push(thread);
    }

    // Closes every Explore session, then waits for the sessions and the changes to finish.
    fn join(&self) {
        let open: Vec<Arc<explore::Session>> = self
            .explores
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .cloned()
            .collect();
        for session in open {
            session.close();
        }
        let explorers: Vec<JoinHandle<()>> = self
            .explorers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
            .collect();
        for thread in explorers {
            let _ = thread.join();
        }
        let threads: Vec<JoinHandle<()>> = self
            .threads
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain()
            .map(|(_, thread)| thread)
            .collect();
        for thread in threads {
            let _ = thread.join();
        }
    }
}

fn respond(driver: &Arc<Driver>, mut request: Request, token: &str) {
    let (path, query) = request.url().split_once('?').unwrap_or((request.url(), ""));
    let (path, query) = (path.to_string(), query.to_string());
    let in_query = query.split('&').any(|p| p == format!("t={token}"));
    let in_header = request
        .headers()
        .iter()
        .any(|h| h.field.equiv("X-Fx-Token") && h.value == token);
    let last: Option<u64> = request
        .headers()
        .iter()
        .find(|h| h.field.equiv("Last-Event-ID"))
        .and_then(|h| h.value.as_str().parse().ok());
    let mut body = String::new();
    if in_header && *request.method() == tiny_http::Method::Post {
        let _ = request.as_reader().read_to_string(&mut body);
    }
    let response = match path.as_str() {
        "/" if !in_query => reply(
            401,
            "text/plain",
            b"Open the address fx printed; it carries the token.".to_vec(),
        ),
        "/" => file("index.html"),
        p if p.starts_with("/assets/") => file(&p[1..]),
        // EventSource cannot send headers, so the streams alone take the token from the query.
        p if (in_query || in_header)
            && *request.method() == tiny_http::Method::Get
            && let Some(reply) = stream(driver, p, last) =>
        {
            reply
        }
        p if p.starts_with("/api/") && !in_header => status(401),
        p if p.starts_with("/api/") => match api::handle(driver, request.method(), p, &body) {
            Ok(Some(value)) => json(&value),
            Ok(None) => status(404),
            Err(e) if e.is::<explore::Busy>() => {
                json(&serde_json::json!({ "error": e.to_string() })).with_status_code(409)
            }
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

fn stream(driver: &Arc<Driver>, path: &str, last: Option<u64>) -> Option<Reply> {
    let headers = vec![
        header("Content-Type", "text/event-stream"),
        header("Cache-Control", "no-cache"),
    ];
    let body: Box<dyn Read + Send> = if path == "/api/events" {
        let ctx = &driver.ctx;
        let mut tail = Tail::new(ctx.log.path().to_path_buf(), ctx.log.project().to_string());
        let first = tail.start(last).unwrap_or_default();
        Box::new(Sse::new(first, move || tail.batch()))
    } else {
        let number: u64 = if path == "/api/shell" {
            PROJECT
        } else {
            path.strip_prefix("/api/runs/")?
                .strip_suffix("/shell")?
                .parse()
                .ok()?
        };
        match driver.shells.attach(number, last.unwrap_or(0)) {
            Ok((at, rx)) => {
                let mut shell = ShellOut {
                    rx,
                    at,
                    carry: Vec::new(),
                    done: false,
                };
                Box::new(Sse::new(Vec::new(), move || shell.batch()))
            }
            Err(e) => {
                return Some(
                    json(&serde_json::json!({ "error": format!("{e:#}") })).with_status_code(404),
                );
            }
        }
    };
    Some(Response::new(StatusCode(200), headers, body, None, None))
}

// A Server-Sent Events body: each batch a source yields, a ping while it yields nothing, the end
// when it yields None.
struct Sse<F> {
    next: F,
    pending: Vec<u8>,
    sent: Instant,
}

impl<F: FnMut() -> io::Result<Option<Vec<u8>>>> Sse<F> {
    fn new(first: Vec<u8>, next: F) -> Self {
        let mut sse = Sse {
            next,
            pending: first,
            sent: Instant::now(),
        };
        if !sse.pending.is_empty() {
            pad(&mut sse.pending);
        }
        sse
    }
}

// shortcut: tiny_http's chunked writer holds 8 KiB before sending, so each batch is padded past
// it with a comment the browser ignores; swap the writer if the streams get chatty.
fn pad(out: &mut Vec<u8>) {
    out.extend(format!(":{}\n\n", " ".repeat(PAD)).into_bytes());
}

impl<F: FnMut() -> io::Result<Option<Vec<u8>>>> Read for Sse<F> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        while self.pending.is_empty() {
            if out::interrupted() {
                return Ok(0);
            }
            match (self.next)()? {
                None => return Ok(0),
                Some(batch) if !batch.is_empty() => self.pending = batch,
                Some(_) if self.sent.elapsed() >= KEEPALIVE => self.pending = b": ping".to_vec(),
                Some(_) => continue,
            }
            pad(&mut self.pending);
            self.sent = Instant::now();
        }
        let n = buf.len().min(self.pending.len());
        buf[..n].copy_from_slice(&self.pending[..n]);
        self.pending.drain(..n);
        Ok(n)
    }
}

// A shell's output: each chunk as a `data` event holding a JSON string and, as its id, the byte
// it ends at; then one `exited` event.
struct ShellOut {
    rx: Receiver<Out>,
    at: u64,
    carry: Vec<u8>,
    done: bool,
}

impl ShellOut {
    fn batch(&mut self) -> io::Result<Option<Vec<u8>>> {
        if self.done {
            return Ok(None);
        }
        let mut out = Vec::new();
        match self.rx.recv_timeout(Duration::from_millis(300)) {
            Ok(first) => {
                self.push(&mut out, first);
                // A keystroke echoes in several reads; one padded batch carries them all.
                while !self.done
                    && out.len() < PAD
                    && let Ok(more) = self.rx.recv_timeout(Duration::from_millis(10))
                {
                    self.push(&mut out, more);
                }
            }
            Err(RecvTimeoutError::Disconnected) => return Ok(None),
            Err(RecvTimeoutError::Timeout) => {}
        }
        Ok(Some(out))
    }

    fn push(&mut self, out: &mut Vec<u8>, next: Out) {
        match next {
            Out::Data(bytes) => {
                self.carry.extend(bytes);
                // A split sequence at the end waits for the next chunk; a bad byte is replaced.
                let whole = match std::str::from_utf8(&self.carry) {
                    Ok(_) => self.carry.len(),
                    Err(e) if e.error_len().is_none() => e.valid_up_to(),
                    Err(_) => self.carry.len(),
                };
                if whole == 0 {
                    return;
                }
                let text = String::from_utf8_lossy(&self.carry[..whole]).into_owned();
                self.carry.drain(..whole);
                self.at += whole as u64;
                let json = serde_json::to_string(&text).expect("a string that serialises");
                let at = self.at;
                out.extend(format!("event: data\nid: {at}\ndata: {json}\n\n").into_bytes());
            }
            Out::Exited(code) => {
                out.extend(format!("event: exited\ndata: {{\"code\":{code}}}\n\n").into_bytes());
                self.done = true;
            }
        }
    }
}

// The project's records: the last few, then each one appended to the log. Each carries, as its
// id, the offset it ends at.
struct Tail {
    path: PathBuf,
    project: String,
    offset: u64,
}

impl Tail {
    fn new(path: PathBuf, project: String) -> Self {
        Tail {
            path,
            project,
            offset: 0,
        }
    }

    // Reads back from the end in growing windows, so the last records do not cost the whole log.
    fn start(&mut self, last: Option<u64>) -> io::Result<Vec<u8>> {
        let len = match std::fs::metadata(&self.path) {
            Ok(meta) => meta.len(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => 0,
            Err(e) => return Err(e),
        };
        if let Some(last) = last.filter(|&last| last <= len) {
            self.offset = last;
            return Ok(Vec::new());
        }
        let mut window = 64 * 1024;
        loop {
            let from = len.saturating_sub(window);
            self.offset = from;
            let lines = self.fresh(from > 0)?;
            if lines.len() >= HISTORY || from == 0 {
                return Ok(format(&lines[lines.len().saturating_sub(HISTORY)..]));
            }
            window *= 4;
        }
    }

    fn batch(&mut self) -> io::Result<Option<Vec<u8>>> {
        let lines = self.fresh(false)?;
        if lines.is_empty() {
            std::thread::sleep(Duration::from_millis(300));
        }
        Ok(Some(format(&lines)))
    }

    // The whole lines appended since the last read that belong to this project, each with the
    // offset it ends at. `mid_line` skips a first line the offset falls inside.
    fn fresh(&mut self, mid_line: bool) -> io::Result<Vec<(u64, String)>> {
        let mut file = match File::open(&self.path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        file.lock_shared()?;
        file.seek(SeekFrom::Start(self.offset))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let whole = bytes.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        let mut lines = bytes[..whole].split_inclusive(|&b| b == b'\n');
        let mut at = self.offset;
        if mid_line && let Some(part) = lines.next() {
            at += part.len() as u64;
        }
        let mut kept = Vec::new();
        for line in lines {
            at += line.len() as u64;
            if let Ok(text) = std::str::from_utf8(line)
                && serde_json::from_str::<Record>(text).is_ok_and(|r| r.project == self.project)
            {
                kept.push((at, text.trim_end().to_string()));
            }
        }
        self.offset += whole as u64;
        Ok(kept)
    }
}

fn format(lines: &[(u64, String)]) -> Vec<u8> {
    lines
        .iter()
        .flat_map(|(at, line)| format!("id: {at}\ndata: {line}\n\n").into_bytes())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_output_waits_for_a_split_sequence_and_replaces_a_bad_byte() {
        let (_tx, rx) = std::sync::mpsc::channel();
        let mut shell = ShellOut {
            rx,
            at: 0,
            carry: Vec::new(),
            done: false,
        };
        let mut out = Vec::new();
        shell.push(&mut out, Out::Data(vec![0xe2, 0x9c]));
        assert!(out.is_empty());
        shell.push(&mut out, Out::Data(vec![0x93, b'!']));
        assert_eq!(
            String::from_utf8_lossy(&out),
            "event: data\nid: 4\ndata: \"✓!\"\n\n"
        );
        out.clear();
        shell.push(&mut out, Out::Data(vec![0x80, b'o', b'k']));
        assert_eq!(
            String::from_utf8_lossy(&out),
            "event: data\nid: 7\ndata: \"\u{fffd}ok\"\n\n"
        );
    }

    #[test]
    fn the_tail_reads_history_from_the_end_and_resumes_where_a_reconnect_got_to() {
        let path = std::env::temp_dir().join(format!("fx-tail-{}.jsonl", std::process::id()));
        let record = |project: &str, issue: u64| {
            format!(
                r#"{{"at":1,"project":"{project}","issue":{issue},"type":"revised","notes":"{}"}}"#,
                "x".repeat(80)
            ) + "\n"
        };
        let mut log = String::new();
        (1..=60).for_each(|n| log += &record("a", n));
        (0..2000).for_each(|_| log += &record("b", 0));
        log += &record("a", 61);
        std::fs::write(&path, &log).unwrap();
        let ids = |out: &[u8]| -> Vec<u64> {
            String::from_utf8_lossy(out)
                .lines()
                .filter_map(|l| l.strip_prefix("id: ")?.parse().ok())
                .collect()
        };

        let mut tail = Tail::new(path.clone(), "a".into());
        let history = tail.start(None).unwrap();
        let text = String::from_utf8_lossy(&history);
        assert_eq!(ids(&history).len(), HISTORY);
        assert!(text.contains(r#""issue":12,"#) && !text.contains(r#""issue":11,"#));
        assert_eq!(*ids(&history).last().unwrap(), log.len() as u64);

        std::fs::write(&path, log.clone() + &record("a", 62)).unwrap();
        let mut again = Tail::new(path.clone(), "a".into());
        assert!(again.start(Some(log.len() as u64)).unwrap().is_empty());
        let next = again.batch().unwrap().unwrap();
        assert!(String::from_utf8_lossy(&next).contains(r#""issue":62,"#));
        assert_eq!(ids(&next).len(), 1);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn tokens_are_hex_and_differ() {
        let (a, b) = (token().unwrap(), token().unwrap());
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }
}
