// Runs real agents end to end on the cases under evals/ and appends a row per case to
// evals/results.tsv. It costs real money, so only `just eval` runs it. Build `fx` and the examples
// first: it finds `fx` and `fake_gh` beside its own executable.
use serde_json::{Value, json};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use std::{env, process};

const LABELS: [&str; 20] = [
    "fx: parent",
    "fx: needs info",
    "fx: split",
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
];

const COLUMNS: [&str; 8] = [
    "time", "commit", "case", "pass", "verdict", "stage", "usd", "secs",
];

struct Case {
    name: String,
    dir: PathBuf,
    title: String,
    body: String,
    expect: String,
    check: Option<String>,
}

struct Row {
    pass: bool,
    verdict: String,
    stage: String,
    usd: f64,
    secs: u64,
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let cases = match select(&root.join("evals"), env::args().skip(1).collect()) {
        Ok(cases) => cases,
        Err(message) => {
            eprintln!("{message}");
            process::exit(1);
        }
    };
    let commit = commit(&root);
    let mut failed = false;
    for case in &cases {
        println!("{}: running", case.name);
        let row = run(case);
        println!(
            "{}: {} (verdict {}, stage {}, ${:.2}, {}s)",
            case.name,
            if row.pass { "pass" } else { "FAIL" },
            row.verdict,
            row.stage,
            row.usd,
            row.secs
        );
        failed |= !row.pass;
        append(&root.join("evals/results.tsv"), &commit, case, &row);
    }
    process::exit(i32::from(failed));
}

fn select(evals: &Path, named: Vec<String>) -> Result<Vec<Case>, String> {
    let mut available: Vec<String> = fs::read_dir(evals)
        .map_err(|e| format!("{}: {e}", evals.display()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("case.json").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    available.sort();
    let names = if named.is_empty() {
        available.clone()
    } else {
        named
    };
    if let Some(unknown) = names.iter().find(|n| !available.contains(n)) {
        return Err(format!(
            "no eval case named {unknown}; the cases are: {}",
            available.join(", ")
        ));
    }
    Ok(names.into_iter().map(|n| load(evals, n)).collect())
}

fn load(evals: &Path, name: String) -> Case {
    let dir = evals.join(&name);
    let spec: Value = serde_json::from_str(&fs::read_to_string(dir.join("case.json")).unwrap())
        .unwrap_or_else(|e| panic!("{name}/case.json: {e}"));
    let text = |key: &str| spec[key].as_str().map(String::from);
    Case {
        title: text("title").unwrap_or_else(|| panic!("{name}/case.json needs a title")),
        body: text("body").unwrap_or_else(|| panic!("{name}/case.json needs a body")),
        expect: text("expect").unwrap_or_else(|| panic!("{name}/case.json needs expect")),
        check: text("check"),
        name,
        dir,
    }
}

fn commit(root: &Path) -> String {
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    let dirty = if git(&["status", "--porcelain"]).is_empty() {
        ""
    } else {
        "-dirty"
    };
    format!("{}{dirty}", git(&["rev-parse", "--short", "HEAD"]))
}

fn run(case: &Case) -> Row {
    let started = Instant::now();
    let dir = env::temp_dir().join(format!("fx-eval-{}-{}", process::id(), case.name));
    let _ = fs::remove_dir_all(&dir);
    let sandbox = Sandbox::new(case, dir.clone());

    let mut errored = !sandbox.fx(&["triage", "1"]);
    let mut verdict = sandbox.verdict();
    if case.expect != "needs_info" && !errored {
        errored = !sandbox.fx(&["go", "1"]);
    }
    if verdict.is_empty() {
        verdict = sandbox.verdict();
    }
    let stage = sandbox.stage();

    let mut pass = !errored && verdict == case.expect;
    if pass && case.expect == "ready" {
        pass = stage == "merged" && sandbox.grade(case);
    }
    let usd = sandbox.usd();
    if env::var_os("FX_KEEP").is_none() {
        let _ = fs::remove_dir_all(&dir);
    } else {
        println!("{}: kept {}", case.name, dir.display());
    }
    Row {
        pass,
        verdict,
        stage,
        usd,
        secs: started.elapsed().as_secs(),
    }
}

struct Sandbox {
    repo: PathBuf,
    home: PathBuf,
    store: PathBuf,
    bin: PathBuf,
    fx: PathBuf,
}

impl Sandbox {
    fn new(case: &Case, dir: PathBuf) -> Self {
        let me = env::current_exe().unwrap();
        let built = me.parent().unwrap();
        let fx = built.parent().unwrap().join("fx");
        let fake_gh = built.join("fake_gh");
        for tool in [&fx, &fake_gh] {
            assert!(
                tool.exists(),
                "{} is missing; run `just eval`, which builds it",
                tool.display()
            );
        }
        let (repo, home, bin) = (dir.join("repo"), dir.join("home"), dir.join("bin"));
        for d in [&home, &bin] {
            fs::create_dir_all(d).unwrap();
        }
        copy(&case.dir.join("project"), &repo);
        std::os::unix::fs::symlink(&fake_gh, bin.join("gh")).unwrap();

        // The person's agents and tiers apply; without a settings file, factory's defaults do.
        let settings = PathBuf::from(env::var_os("HOME").unwrap()).join(".factory/settings.jsonc");
        if settings.exists() {
            fs::copy(&settings, home.join("settings.jsonc"))
                .unwrap_or_else(|e| panic!("{}: {e}", settings.display()));
        }

        let store = dir.join("gh.json");
        let issue = json!({ "number": 1, "title": case.title, "body": case.body });
        fs::write(
            &store,
            json!({ "issues": [issue], "labels": LABELS }).to_string(),
        )
        .unwrap();

        let sandbox = Sandbox {
            repo,
            home,
            store,
            bin,
            fx,
        };
        for args in [
            &["init", "-q", "-b", "main"][..],
            &["config", "user.email", "eval@example.com"],
            &["config", "user.name", "Eval"],
            &["remote", "add", "origin", "https://github.com/test/app.git"],
            &["add", "-A"],
            &["commit", "-q", "-m", "chore: start"],
        ] {
            let status = Command::new("git")
                .arg("-C")
                .arg(&sandbox.repo)
                .args(args)
                .status()
                .unwrap();
            assert!(status.success(), "git {args:?} failed");
        }
        sandbox
    }

    fn fx(&self, args: &[&str]) -> bool {
        let path = format!("{}:{}", self.bin.display(), env::var("PATH").unwrap());
        let status = Command::new(&self.fx)
            .args(args)
            .current_dir(&self.repo)
            .env("PATH", path)
            .env("FACTORY_HOME", &self.home)
            .env("FAKE_GH_STORE", &self.store)
            .env("FACTORY_YES", "1")
            .stdin(Stdio::null())
            .status()
            .unwrap();
        status.success()
    }

    fn verdict(&self) -> String {
        lines(&self.home.join("events.jsonl"))
            .iter()
            .rev()
            .find(|r| r["type"] == "triaged")
            .and_then(|r| r["verdict"]["state"].as_str().map(String::from))
            .unwrap_or_default()
    }

    fn stage(&self) -> String {
        let store: Value = serde_json::from_str(&fs::read_to_string(&self.store).unwrap()).unwrap();
        store["issues"][0]["labels"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|l| l.as_str()?.strip_prefix("fx: "))
            .next()
            .unwrap_or("none")
            .to_string()
    }

    fn usd(&self) -> f64 {
        lines(&self.home.join("costs.jsonl"))
            .iter()
            .filter_map(|c| c["usd"].as_f64())
            .sum()
    }

    fn grade(&self, case: &Case) -> bool {
        let Some(check) = &case.check else {
            return false;
        };
        copy(&case.dir.join("hidden"), &self.repo);
        Command::new("sh")
            .arg("-c")
            .arg(check)
            .current_dir(&self.repo)
            .status()
            .is_ok_and(|s| s.success())
    }
}

fn lines(path: &Path) -> Vec<Value> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    let status = Command::new("cp")
        .arg("-R")
        .arg(format!("{}/.", from.display()))
        .arg(to)
        .status()
        .unwrap();
    assert!(status.success(), "copying {} failed", from.display());
}

fn append(path: &Path, commit: &str, case: &Case, row: &Row) {
    let new = !path.exists();
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    if new {
        writeln!(file, "{}", COLUMNS.join("\t")).unwrap();
    }
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    writeln!(
        file,
        "{time}\t{commit}\t{}\t{}\t{}\t{}\t{:.4}\t{}",
        case.name, row.pass, row.verdict, row.stage, row.usd, row.secs
    )
    .unwrap();
}
