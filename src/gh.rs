use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::io::Write;
use std::process::{Command, Stdio};

pub const NEEDS_YOU: &str = "fx: needs you";

// factory's stage labels, in the order an issue moves through them, with their colours.
pub const STAGES: [(&str, &str); 10] = [
    ("fx: needs info", "d93f0b"),
    ("fx: split", "fbca04"),
    ("fx: ready", "0e8a16"),
    ("fx: queued", "c5def5"),
    ("fx: shaping", "bfd4f2"),
    ("fx: proposed", "fef2c0"),
    ("fx: building", "1d76db"),
    ("fx: ready to merge", "0e8a16"),
    ("fx: failed", "b60205"),
    ("fx: merged", "6f42c1"),
];

#[derive(Deserialize, Clone)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub comments: Vec<Comment>,
    #[serde(default)]
    pub labels: Vec<Label>,
}

#[derive(Deserialize, Clone)]
pub struct Comment {
    #[serde(default)]
    pub author: Author,
    #[serde(default)]
    pub body: String,
}

#[derive(Deserialize, Clone, Default)]
pub struct Author {
    #[serde(default)]
    pub login: String,
}

#[derive(Deserialize, Clone)]
pub struct Label {
    pub name: String,
}

impl Issue {
    pub fn has(&self, label: &str) -> bool {
        self.labels.iter().any(|l| l.name == label)
    }

    // The stage label's name without `fx: `, if the issue has one.
    pub fn stage(&self) -> Option<&str> {
        self.labels
            .iter()
            .find(|l| STAGES.iter().any(|(s, _)| *s == l.name))
            .and_then(|l| l.name.strip_prefix("fx: "))
    }
}

const FIELDS: &str = "number,title,body,comments,labels";

// GitHub through the gh CLI. Nothing is cached: every read asks GitHub.
pub struct Gh {
    pub repo: String,
}

impl Gh {
    pub fn list(&self) -> Result<Vec<Issue>> {
        let json = gh(
            &[
                "issue", "list", "--repo", &self.repo, "--state", "open", "--limit", "200",
                "--json", FIELDS,
            ],
            None,
        )?;
        Ok(serde_json::from_str(&json)?)
    }

    pub fn view(&self, number: u64) -> Result<Issue> {
        let n = number.to_string();
        let json = gh(
            &["issue", "view", &n, "--repo", &self.repo, "--json", FIELDS],
            None,
        )?;
        Ok(serde_json::from_str(&json)?)
    }

    pub fn comment(&self, number: u64, body: &str) -> Result<()> {
        let n = number.to_string();
        gh(
            &[
                "issue",
                "comment",
                &n,
                "--repo",
                &self.repo,
                "--body-file",
                "-",
            ],
            Some(body),
        )?;
        Ok(())
    }

    pub fn edit_body(&self, number: u64, body: &str) -> Result<()> {
        let n = number.to_string();
        gh(
            &[
                "issue",
                "edit",
                &n,
                "--repo",
                &self.repo,
                "--body-file",
                "-",
            ],
            Some(body),
        )?;
        Ok(())
    }

    // Moves the issue to `stage` (or to none), sets `fx: needs you`, and adds `add`, in one call.
    pub fn label(
        &self,
        issue: &Issue,
        stage: Option<&str>,
        needs_you: bool,
        add: &[&str],
    ) -> Result<()> {
        let mut adding: Vec<&str> = add.iter().copied().filter(|l| !issue.has(l)).collect();
        if let Some(stage) = stage.filter(|s| !issue.has(s)) {
            adding.push(stage);
        }
        if needs_you && !issue.has(NEEDS_YOU) {
            adding.push(NEEDS_YOU);
        }
        let removing: Vec<&str> = issue
            .labels
            .iter()
            .map(|l| l.name.as_str())
            .filter(|l| {
                (STAGES.iter().any(|(s, _)| s == l) && Some(*l) != stage)
                    || (*l == NEEDS_YOU && !needs_you)
            })
            .collect();
        if adding.is_empty() && removing.is_empty() {
            return Ok(());
        }
        let n = issue.number.to_string();
        let mut args = vec!["issue", "edit", &n, "--repo", &self.repo];
        let (add, remove) = (adding.join(","), removing.join(","));
        if !adding.is_empty() {
            args.extend(["--add-label", &add]);
        }
        if !removing.is_empty() {
            args.extend(["--remove-label", &remove]);
        }
        gh(&args, None)
            .context("setting labels; if factory's labels are missing, run `fx init`")?;
        Ok(())
    }

    pub fn assign_me(&self, number: u64) -> Result<()> {
        let n = number.to_string();
        gh(
            &[
                "issue",
                "edit",
                &n,
                "--repo",
                &self.repo,
                "--add-assignee",
                "@me",
            ],
            None,
        )?;
        Ok(())
    }

    pub fn create_label(&self, name: &str, color: &str) -> Result<()> {
        gh(
            &[
                "label", "create", name, "--repo", &self.repo, "--color", color, "--force",
            ],
            None,
        )?;
        Ok(())
    }

    pub fn signed_in(&self) -> bool {
        gh(&["auth", "status"], None).is_ok()
    }
}

fn gh(args: &[&str], input: Option<&str>) -> Result<String> {
    let mut child = Command::new("gh")
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("running gh; install the GitHub CLI from https://cli.github.com")?;
    if let (Some(text), Some(mut stdin)) = (input, child.stdin.take()) {
        stdin.write_all(text.as_bytes())?;
    }
    let out = child.wait_with_output()?;
    if !out.status.success() {
        bail!(
            "gh {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8(out.stdout)?)
}
