// Shared by every test file, and each uses only some of it.
#![allow(dead_code)]

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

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
            "fx: needs info",
            "fx: split",
            "fx: ready",
            "fx: queued",
            "fx: shaping",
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
        git(
            &repo,
            &["remote", "add", "origin", "https://github.com/test/app.git"],
        );
        fs::write(repo.join("README.md"), "# app\n").unwrap();
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "-m", "chore: start"]);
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
        let path = format!("{}:{}", self.bin.display(), std::env::var("PATH").unwrap());
        Command::new(env!("CARGO_BIN_EXE_fx"))
            .args(args)
            .current_dir(&self.repo)
            .env("PATH", path)
            .env("FACTORY_HOME", &self.home)
            .env("FAKE_GH_STORE", &self.store)
            .env_remove("FACTORY_YES")
            .envs(env.iter().copied())
            .stdin(Stdio::null())
            .output()
            .unwrap()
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

    pub fn events(&self) -> Vec<Value> {
        fs::read_to_string(self.home.join("events.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        if std::env::var_os("FX_KEEP").is_none() {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
}

pub fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}
