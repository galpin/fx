// Shared by every test file, and each uses only some of it.
#![allow(dead_code)]

use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const LIMIT: Duration = Duration::from_secs(60);

// Runs `command` in a process group of its own and panics, after killing the whole group, if it
// has not exited within `limit`.
pub fn run(mut command: Command, limit: Duration) -> Output {
    let shown = format!("{:?}", command.get_args().collect::<Vec<_>>());
    let mut child = command
        .process_group(0)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let drain = |mut pipe: Box<dyn Read + Send>| {
        thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = pipe.read_to_end(&mut bytes);
            bytes
        })
    };
    let stdout = drain(Box::new(child.stdout.take().unwrap()));
    let stderr = drain(Box::new(child.stderr.take().unwrap()));
    let started = Instant::now();
    let mut status = None;
    while started.elapsed() < limit {
        status = child.try_wait().unwrap();
        if status.is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    let Some(status) = status else {
        unsafe { libc::killpg(child.id() as i32, libc::SIGKILL) };
        child.wait().unwrap();
        let (stdout, stderr) = (stdout.join().unwrap(), stderr.join().unwrap());
        panic!(
            "fx {shown} did not finish within {limit:?}\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&stdout),
            String::from_utf8_lossy(&stderr)
        );
    };
    Output {
        status,
        stdout: stdout.join().unwrap(),
        stderr: stderr.join().unwrap(),
    }
}

// A repository with a fake gh and a scripted agent, in a temporary directory of its own.
pub struct Sandbox {
    pub dir: PathBuf,
    pub repo: PathBuf,
    pub home: PathBuf,
    pub store: PathBuf,
    bin: PathBuf,
}

fn built(name: &str) -> PathBuf {
    let fx = PathBuf::from(env!("CARGO_BIN_EXE_fx"));
    fx.parent().unwrap().join("examples").join(name)
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

impl Sandbox {
    pub fn new(issues: Value) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "fx-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&dir);
        let (repo, home, bin) = (dir.join("repo"), dir.join("home"), dir.join("bin"));
        for d in [&repo, &home, &bin] {
            fs::create_dir_all(d).unwrap();
        }
        std::os::unix::fs::symlink(built("fake_gh"), bin.join("gh")).unwrap();
        let store = dir.join("gh.json");
        let labels: Vec<&str> = [
            "fx: parent",
            "fx: needs info",
            "fx: ready",
            "fx: queued",
            "fx: proposing",
            "fx: proposed",
            "fx: building",
            "fx: ready to merge",
            "fx: failed",
            "fx: merged",
            "fx: needs you",
            "bug",
            "enhancement",
            "performance",
            "documentation",
            "chore",
            "question",
            "duplicate",
            "wontfix",
        ]
        .to_vec();
        fs::write(
            &store,
            json!({ "issues": issues, "labels": labels }).to_string(),
        )
        .unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        git(&repo, &["config", "user.email", "test@example.com"]);
        git(&repo, &["config", "user.name", "Test"]);
        let bare = dir.join("test/app.git");
        fs::create_dir_all(&bare).unwrap();
        git(&bare, &["init", "-q", "--bare", "-b", "main"]);
        git(&repo, &["remote", "add", "origin", bare.to_str().unwrap()]);
        fs::write(repo.join("README.md"), "# app\n").unwrap();
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "-m", "chore: start"]);
        git(&repo, &["push", "-q", "origin", "main"]);
        Sandbox {
            dir,
            repo,
            home,
            store,
            bin,
        }
    }

    // Points the claude agent at the scripted agent playing `turns`.
    pub fn script(&self, turns: Value) {
        let script = self.dir.join("script.json");
        fs::write(&script, json!({ "turns": turns }).to_string()).unwrap();
        let command = format!("{} {}", built("fake_agent").display(), script.display());
        let settings = json!({ "agents": { "claude": { "command": command } } });
        fs::write(self.home.join("settings.jsonc"), settings.to_string()).unwrap();
    }

    // Lays `more` over the user settings the script wrote.
    pub fn settings(&self, more: Value) {
        let path = self.home.join("settings.jsonc");
        let mut settings: Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        for (key, value) in more.as_object().unwrap() {
            settings[key] = value.clone();
        }
        fs::write(path, settings.to_string()).unwrap();
    }

    pub fn fx(&self, args: &[&str]) -> Output {
        self.fx_with(args, &[])
    }

    pub fn fx_with(&self, args: &[&str], env: &[(&str, &str)]) -> Output {
        let mut command = self.command(args, env);
        command.stdin(Stdio::null());
        run(command, LIMIT)
    }

    // Runs fx at a terminal with `typed` waiting, where `\x04` ends input as Ctrl-D does. Every
    // read after `typed` ends input too, so fx never waits on an answer that isn't coming.
    pub fn fx_typing(&self, args: &[&str], typed: &str) -> Output {
        self.fx_typing_with(args, typed, &[])
    }

    pub fn fx_typing_with(&self, args: &[&str], typed: &str, env: &[(&str, &str)]) -> Output {
        let (mut terminal, input) = pty();
        terminal.write_all(typed.as_bytes()).unwrap();
        terminal.write_all(&[4; 16]).unwrap();
        let mut command = self.command(args, env);
        command.stdin(input);
        let out = run(command, LIMIT);
        drop(terminal);
        out
    }

    pub fn spawn(&self, args: &[&str], env: &[(&str, &str)]) -> Running {
        Running(
            self.command(args, env)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        )
    }

    fn command(&self, args: &[&str], env: &[(&str, &str)]) -> Command {
        let path = format!("{}:{}", self.bin.display(), std::env::var("PATH").unwrap());
        let mut command = Command::new(env!("CARGO_BIN_EXE_fx"));
        command
            .args(args)
            .current_dir(&self.repo)
            .env("PATH", path)
            .env("FACTORY_HOME", &self.home)
            .env("FAKE_GH_STORE", &self.store)
            .env("FAKE_GH_ORIGIN", self.dir.join("test/app.git"))
            .env("GIT_EDITOR", "true")
            .env_remove("FACTORY_YES")
            .envs(env.iter().copied());
        command
    }

    pub fn issue(&self, number: u64) -> Value {
        let store: Value = serde_json::from_str(&fs::read_to_string(&self.store).unwrap()).unwrap();
        store["issues"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["number"] == number)
            .cloned()
            .unwrap()
    }

    pub fn labels(&self, number: u64) -> Vec<String> {
        self.issue(number)["labels"]
            .as_array()
            .map(|l| {
                l.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    }

    // Puts the repository's own label `name` back, or takes it away so adding it fails.
    pub fn known_label(&self, name: &str, known: bool) {
        let mut store: Value =
            serde_json::from_str(&fs::read_to_string(&self.store).unwrap()).unwrap();
        let labels = store["labels"].as_array_mut().unwrap();
        labels.retain(|l| l != name);
        if known {
            labels.push(json!(name));
        }
        fs::write(&self.store, store.to_string()).unwrap();
    }

    pub fn origin(&self) -> PathBuf {
        self.dir.join("test/app.git")
    }

    pub fn events(&self) -> Vec<Value> {
        fs::read_to_string(self.home.join("events.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }
}

pub struct Running(pub std::process::Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        if std::env::var_os("FX_KEEP").is_none() {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
}

fn pty() -> (File, OwnedFd) {
    let (mut master, mut slave) = (0, 0);
    let opened = unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(opened, 0, "openpty: {}", std::io::Error::last_os_error());
    for fd in [master, slave] {
        unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) };
    }
    unsafe { (File::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) }
}

pub fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}
