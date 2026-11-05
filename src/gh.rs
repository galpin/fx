use crate::out;
use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

pub const NEEDS_YOU: &str = "fx: needs you";

// An issue's stage, as its `fx:` label shows it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Parent,
    NeedsInfo,
    Ready,
    Queued,
    Proposing,
    Proposed,
    Building,
    ReadyToMerge,
    Failed,
    Merged,
}

impl Phase {
    pub const ALL: [Phase; 10] = [
        Phase::Parent,
        Phase::NeedsInfo,
        Phase::Ready,
        Phase::Queued,
        Phase::Proposing,
        Phase::Proposed,
        Phase::Building,
        Phase::ReadyToMerge,
        Phase::Failed,
        Phase::Merged,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Phase::Parent => "fx: parent",
            Phase::NeedsInfo => "fx: needs info",
            Phase::Ready => "fx: ready",
            Phase::Queued => "fx: queued",
            Phase::Proposing => "fx: proposing",
            Phase::Proposed => "fx: proposed",
            Phase::Building => "fx: building",
            Phase::ReadyToMerge => "fx: ready to merge",
            Phase::Failed => "fx: failed",
            Phase::Merged => "fx: merged",
        }
    }

    pub fn colour(self) -> &'static str {
        match self {
            Phase::Parent => "5319e7",
            Phase::NeedsInfo => "d93f0b",
            Phase::Ready | Phase::ReadyToMerge => "0e8a16",
            Phase::Queued => "c5def5",
            Phase::Proposing => "bfd4f2",
            Phase::Proposed => "fef2c0",
            Phase::Building => "1d76db",
            Phase::Failed => "b60205",
            Phase::Merged => "6f42c1",
        }
    }

    pub fn name(self) -> &'static str {
        &self.label()[4..]
    }
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub author: Author,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub comments: Vec<Comment>,
    #[serde(default)]
    pub labels: Vec<Label>,
    #[serde(rename = "closedAt", default)]
    pub closed_at: Option<String>,
}

// An issue as the REST API shapes it.
#[derive(Deserialize)]
struct Rest {
    id: u64,
    number: u64,
    title: String,
    html_url: String,
    body: Option<String>,
    user: Option<Author>,
    #[serde(default)]
    created_at: String,
    #[serde(default)]
    labels: Vec<Label>,
    closed_at: Option<String>,
}

impl From<Rest> for Issue {
    fn from(rest: Rest) -> Issue {
        Issue {
            number: rest.number,
            title: rest.title,
            url: rest.html_url,
            body: rest.body.unwrap_or_default(),
            author: rest.user.unwrap_or_default(),
            created_at: rest.created_at,
            comments: Vec::new(),
            labels: rest.labels,
            closed_at: rest.closed_at,
        }
    }
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    #[serde(default)]
    pub author: Author,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Deserialize, Serialize, Clone, Default)]
pub struct Author {
    #[serde(default)]
    pub login: String,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct Label {
    pub name: String,
}

impl Issue {
    pub fn has(&self, label: &str) -> bool {
        self.labels.iter().any(|l| l.name == label)
    }

    pub fn kind(&self) -> Option<&'static str> {
        crate::report::Kind::ALL
            .into_iter()
            .map(crate::report::Kind::label)
            .find(|k| self.has(k))
    }

    pub fn phase(&self) -> Option<Phase> {
        Phase::ALL.into_iter().find(|p| self.has(p.label()))
    }
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Pull {
    pub number: u64,
    pub state: String,
    pub url: String,
    pub is_draft: bool,
    pub merge_commit: Option<Commit>,
    pub mergeable: String,
    pub merge_state_status: String,
}

pub enum Merge {
    Done(Pull),
    Behind,
    Conflict,
}

#[derive(Deserialize, Clone)]
pub struct Commit {
    pub oid: String,
}

impl Pull {
    pub fn merged(&self) -> Option<&str> {
        self.merge_commit
            .as_ref()
            .filter(|_| self.state == "MERGED")
            .map(|c| c.oid.as_str())
    }
}

const PULL_FIELDS: &str = "number,state,url,isDraft,mergeCommit,mergeable,mergeStateStatus";
const FIELDS: &str = "number,title,url,body,author,createdAt,comments,labels";
const CLOSED_FIELDS: &str = "number,title,url,body,author,createdAt,comments,labels,closedAt";
const MOST: usize = 200;

// No cache: every read asks GitHub.
pub struct Gh {
    pub repo: String,
}

impl Gh {
    pub fn list(&self, state: &str) -> Result<Vec<Issue>> {
        let most = MOST.to_string();
        let fields = if state == "closed" {
            CLOSED_FIELDS
        } else {
            FIELDS
        };
        let args = [
            "issue", "list", "--repo", &self.repo, "--state", state, "--limit", &most, "--json",
            fields,
        ];
        let issues: Vec<Issue> = parse(&gh(&args, None)?, &args)?;
        if issues.len() == MOST {
            crate::out::detail(&format!("showing the first {MOST} {state} issues"));
        }
        Ok(issues)
    }

    pub fn view(&self, number: u64) -> Result<Issue> {
        let n = number.to_string();
        let args = [
            "issue",
            "view",
            &n,
            "--repo",
            &self.repo,
            "--json",
            CLOSED_FIELDS,
        ];
        parse(&gh(&args, None)?, &args)
    }

    // GitHub's sub-issues of `number`, in its order, open and closed.
    pub fn sub_issues(&self, number: u64) -> Result<Vec<Issue>> {
        let (host, nwo) = self.api_repo();
        let path = format!("repos/{nwo}/issues/{number}/sub_issues?per_page=100");
        let args = api_args(host, &path);
        let issues: Vec<Rest> = parse(&gh(&args, None)?, &args)?;
        Ok(issues.into_iter().map(Issue::from).collect())
    }

    pub fn add_sub_issue(&self, parent: u64, child: u64) -> Result<()> {
        let (host, nwo) = self.api_repo();
        let path = format!("repos/{nwo}/issues/{child}");
        let args = api_args(host, &path);
        let id = parse::<Rest>(&gh(&args, None)?, &args)?.id.to_string();
        let path = format!("repos/{nwo}/issues/{parent}/sub_issues");
        let field = format!("sub_issue_id={id}");
        let mut args = api_args(host, &path);
        args.extend(["--method", "POST", "-F", field.as_str()]);
        gh(&args, None)?;
        Ok(())
    }

    // The host, when the repo is not on github.com, and `OWNER/REPO`, for the paths `gh api` takes.
    fn api_repo(&self) -> (Option<&str>, &str) {
        match self.repo.split_once('/') {
            Some((host, nwo)) if host.contains('.') => (Some(host), nwo),
            _ => (None, &self.repo),
        }
    }

    pub fn create_issue(&self, title: &str, body: &str) -> Result<u64> {
        let args = [
            "issue",
            "create",
            "--repo",
            &self.repo,
            "--title",
            title,
            "--body-file",
            "-",
        ];
        let url = gh(&args, Some(body))?;
        url.trim()
            .rsplit('/')
            .next()
            .and_then(|n| n.parse().ok())
            .with_context(|| format!("gh did not print the new issue's URL: {}", url.trim()))
    }

    pub fn comment(&self, number: u64, body: &str) -> Result<()> {
        self.issue("comment", number, &["--body-file", "-"], Some(body))
    }

    pub fn close(&self, number: u64) -> Result<()> {
        self.issue("close", number, &["--reason", "not planned"], None)
    }

    pub fn edit_body(&self, number: u64, body: &str) -> Result<()> {
        self.issue("edit", number, &["--body-file", "-"], Some(body))
    }

    pub fn edit_title(&self, number: u64, title: &str) -> Result<()> {
        self.issue("edit", number, &["--title", title], None)
    }

    pub fn assign_me(&self, number: u64) -> Result<()> {
        self.issue("edit", number, &["--add-assignee", "@me"], None)
    }

    pub fn browse(&self, number: u64) -> Result<()> {
        self.issue("view", number, &["--web"], None)
    }

    pub fn browse_pull(&self, url: &str) -> Result<()> {
        gh(&["pr", "view", url, "--repo", &self.repo, "--web"], None)?;
        Ok(())
    }

    // Moves the issue to `phase` (or to none), sets `fx: needs you`, adds `add` and takes off
    // `remove`, in one call. It reads the issue's labels afresh, since they change as a change runs.
    pub fn label(
        &self,
        number: u64,
        phase: Option<Phase>,
        needs_you: bool,
        add: &[&str],
        remove: &[&str],
    ) -> Result<()> {
        let issue = &self.view(number)?;
        let stage = phase.map(Phase::label);
        let mut adding: Vec<&str> = add.iter().copied().filter(|l| !issue.has(l)).collect();
        adding.extend(stage.filter(|s| !issue.has(s)));
        if needs_you && !issue.has(NEEDS_YOU) {
            adding.push(NEEDS_YOU);
        }
        let removing: Vec<&str> = issue
            .labels
            .iter()
            .map(|l| l.name.as_str())
            .filter(|l| {
                (Phase::ALL.iter().any(|p| p.label() == *l) && Some(*l) != stage)
                    || (*l == NEEDS_YOU && !needs_you)
                    || remove.contains(l)
            })
            .collect();
        let (add, remove) = (adding.join(","), removing.join(","));
        let mut args = Vec::new();
        if !add.is_empty() {
            args.extend(["--add-label", add.as_str()]);
        }
        if !remove.is_empty() {
            args.extend(["--remove-label", remove.as_str()]);
        }
        if args.is_empty() {
            return Ok(());
        }
        self.issue("edit", issue.number, &args, None)
            .context("setting labels; if factory's labels are missing, run `fx init`")
    }

    pub fn create_label(&self, name: &str, colour: &str) -> Result<()> {
        gh(
            &[
                "label", "create", name, "--repo", &self.repo, "--color", colour,
            ],
            None,
        )?;
        Ok(())
    }

    pub fn rename_label(&self, old: &str, new: &str) -> Result<()> {
        gh(
            &["label", "edit", old, "--repo", &self.repo, "--name", new],
            None,
        )?;
        Ok(())
    }

    pub fn labels(&self) -> Result<Vec<String>> {
        let args = [
            "label", "list", "--repo", &self.repo, "--limit", "1000", "--json", "name",
        ];
        let labels: Vec<Label> = parse(&gh(&args, None)?, &args)?;
        Ok(labels.into_iter().map(|l| l.name).collect())
    }

    pub fn exists(&self) -> bool {
        gh(&["repo", "view", &self.repo, "--json", "name"], None).is_ok()
    }

    pub fn signed_in(&self) -> bool {
        gh(&["auth", "status"], None).is_ok()
    }

    // The pull request from `branch`, if one was ever opened.
    pub fn pull(&self, branch: &str) -> Result<Option<Pull>> {
        let args = [
            "pr",
            "list",
            "--repo",
            &self.repo,
            "--head",
            branch,
            "--state",
            "all",
            "--json",
            PULL_FIELDS,
        ];
        let pulls: Vec<Pull> = parse(&gh(&args, None)?, &args)?;
        let by_state = |state: &str| pulls.iter().position(|p| p.state == state);
        let chosen = by_state("OPEN").or_else(|| by_state("MERGED")).or(Some(0));
        Ok(chosen.and_then(|i| pulls.into_iter().nth(i)))
    }

    pub fn open_pull(&self, branch: &str, base: &str, message: &str, draft: bool) -> Result<Pull> {
        let (title, body) = message.split_once('\n').unwrap_or((message, ""));
        let mut args = vec![
            "pr",
            "create",
            "--repo",
            &self.repo,
            "--head",
            branch,
            "--base",
            base,
            "--title",
            title.trim(),
            "--body-file",
            "-",
        ];
        if draft {
            args.push("--draft");
        }
        gh(&args, Some(body.trim()))?;
        self.pull(branch)?.with_context(|| {
            format!("opened a pull request for {branch}, but GitHub does not list it")
        })
    }

    pub fn ready_pull(&self, pull: &Pull, ready: bool) -> Result<()> {
        let n = pull.number.to_string();
        let mut args = vec!["pr", "ready", &n, "--repo", &self.repo];
        if !ready {
            args.push("--undo");
        }
        gh(&args, None)?;
        Ok(())
    }

    // Squash-merges the pull request, then reads it back: GitHub may queue or hold the merge.
    pub fn merge_pull(&self, pull: &Pull, message: &str) -> Result<Merge> {
        let n = pull.number.to_string();
        let (subject, body) = message.split_once('\n').unwrap_or((message, ""));
        let args = [
            "pr",
            "merge",
            &n,
            "--repo",
            &self.repo,
            "--squash",
            "--subject",
            subject.trim(),
            "--body",
            body.trim(),
        ];
        if let Some(stopped) = self.squash_merge(&n, &args)? {
            return Ok(stopped);
        }
        Ok(Merge::Done(self.read_pull(&n)?))
    }

    fn read_pull(&self, n: &str) -> Result<Pull> {
        let args = ["pr", "view", n, "--repo", &self.repo, "--json", PULL_FIELDS];
        parse(&gh(&args, None)?, &args)
    }

    // GitHub works out a pull request's mergeability in the background, so it can refuse a merge
    // that a moment later it accepts. A refusal is judged by the pull request's state, not by its
    // wording. Returns None once merged, or why a retry cannot fix it.
    fn squash_merge(&self, n: &str, args: &[&str]) -> Result<Option<Merge>> {
        let base = env::var("FX_MERGE_RETRY_WAIT_MS")
            .ok()
            .and_then(|ms| ms.parse().ok())
            .map_or(Duration::from_secs(2), Duration::from_millis);
        let mut waits = MERGE_BACKOFF.iter();
        let mut last_read = None;
        loop {
            let err = match gh(args, None) {
                Ok(_) => return Ok(None),
                Err(err) => err,
            };
            let message = err.to_string();
            if PERMANENT_SIGNS.iter().any(|sign| message.contains(sign)) {
                return Err(err);
            }
            if message.contains("GraphQL:") {
                let state = self.read_pull(n)?;
                match state.merge_state_status.as_str() {
                    "BEHIND" => return Ok(Some(Merge::Behind)),
                    "DIRTY" => return Ok(Some(Merge::Conflict)),
                    "BLOCKED" => bail!(
                        "#{n} needs reviews or required checks before GitHub will merge it: {message}"
                    ),
                    _ => {}
                }
                last_read = Some(state);
            } else if !TRANSIENT_SIGNS.iter().any(|sign| message.contains(sign)) {
                return Err(err);
            }
            let Some(factor) = waits.next() else {
                return Err(match last_read {
                    Some(state) => anyhow!(
                        "{message} (mergeable {}, mergeStateStatus {})",
                        state.mergeable,
                        state.merge_state_status
                    ),
                    None => err,
                });
            };
            if factor == &MERGE_BACKOFF[0] {
                out::waiting(&format!("waiting for GitHub to finish checking #{n}…"));
            }
            thread::sleep(base * *factor);
        }
    }

    fn issue(&self, verb: &str, number: u64, extra: &[&str], input: Option<&str>) -> Result<()> {
        let n = number.to_string();
        let mut args = vec!["issue", verb, &n, "--repo", &self.repo];
        args.extend(extra);
        gh(&args, input)?;
        Ok(())
    }
}

pub const IMAGE_EXTENSIONS: [&str; 4] = ["png", "jpg", "gif", "webp"];

// Saves the image at `url` in `dir` as `name` plus the extension of its format, with the
// person's gh login, and removes it again unless it is a PNG, JPEG, GIF or WebP.
pub fn download_image(url: &str, dir: &Path, name: &str) -> Result<PathBuf> {
    let path = dir.join(name);
    let path = path.as_path();
    let token = gh(&["auth", "token"], None)?;
    let config = format!("header = \"Authorization: Bearer {}\"\n", token.trim());
    let mut child = Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--fail",
            "--location",
            "--config",
            "-",
            "--output",
        ])
        .arg(path)
        .arg(url)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .context("running curl; install curl to let agents read images")?;
    // curl can exit before it reads its config; its exit status is the error to report.
    let config_sent = child
        .stdin
        .take()
        .context("curl has no stdin")?
        .write_all(config.as_bytes());
    let out = child.wait_with_output()?;
    if !out.status.success() {
        let _ = fs::remove_file(path);
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    config_sent?;
    let mut head = [0; 12];
    let read = File::open(path)?.read(&mut head)?;
    let Some(extension) = image_extension(&head[..read]) else {
        fs::remove_file(path)?;
        bail!("it is not a PNG, JPEG, GIF or WebP image");
    };
    let named = path.with_extension(extension);
    fs::rename(path, &named)?;
    Ok(named)
}

fn image_extension(head: &[u8]) -> Option<&'static str> {
    if head.starts_with(b"\x89PNG") {
        Some("png")
    } else if head.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpg")
    } else if head.starts_with(b"GIF8") {
        Some("gif")
    } else if head.starts_with(b"RIFF") && head.get(8..12) == Some(b"WEBP") {
        Some("webp")
    } else {
        None
    }
}

const MERGE_BACKOFF: [u32; 5] = [1, 2, 4, 8, 15];
const PERMANENT_SIGNS: [&str; 4] = [
    "Resource not accessible",
    "Could not resolve to",
    "Bad credentials",
    "must have admin rights",
];
const TRANSIENT_SIGNS: [&str; 5] = ["timeout", "timed out", "connection", "HTTP 5", "EOF"];

pub fn is_gone(err: &anyhow::Error) -> bool {
    format!("{err:#}").contains("Could not resolve to an Issue")
}

fn parse<T: for<'de> Deserialize<'de>>(json: &str, args: &[&str]) -> Result<T> {
    serde_json::from_str(json).with_context(|| {
        format!(
            "reading the output of `gh {}`; is gh up to date?",
            args.join(" ")
        )
    })
}

// `gh api` takes the host from `--hostname`, so the path has no host in it.
fn api_args<'a>(host: Option<&'a str>, path: &'a str) -> Vec<&'a str> {
    let mut args = vec!["api"];
    if let Some(host) = host {
        args.extend(["--hostname", host]);
    }
    args.push(path);
    args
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
    // gh can exit before it reads its input; its exit status is the error to report.
    let input_sent = match (input, child.stdin.take()) {
        (Some(text), Some(mut stdin)) => stdin.write_all(text.as_bytes()),
        _ => Ok(()),
    };
    let out = child.wait_with_output()?;
    if !out.status.success() {
        bail!(
            "gh {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    input_sent?;
    Ok(String::from_utf8(out.stdout)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::repo_from_url;

    #[test]
    fn api_calls_take_an_enterprise_host_from_hostname() {
        let enterprise = Gh {
            repo: repo_from_url("https://rbtg.ghe.com/rbt/rbot.git").unwrap(),
        };
        let (host, nwo) = enterprise.api_repo();
        assert_eq!((host, nwo), (Some("rbtg.ghe.com"), "rbt/rbot"));
        assert_eq!(
            api_args(host, "repos/rbt/rbot/issues/28/sub_issues"),
            [
                "api",
                "--hostname",
                "rbtg.ghe.com",
                "repos/rbt/rbot/issues/28/sub_issues"
            ]
        );
    }

    #[test]
    fn api_calls_on_github_com_take_no_hostname() {
        let github = Gh {
            repo: repo_from_url("https://github.com/rbt/rbot.git").unwrap(),
        };
        let (host, nwo) = github.api_repo();
        assert_eq!((host, nwo), (None, "rbt/rbot"));
        assert_eq!(
            api_args(host, "repos/rbt/rbot/issues/28/sub_issues"),
            ["api", "repos/rbt/rbot/issues/28/sub_issues"]
        );
    }

    #[test]
    fn recognises_an_issue_that_was_deleted() {
        let gone = anyhow::anyhow!(
            "gh issue view 12: GraphQL: Could not resolve to an Issue with the number of 12."
        );
        assert!(is_gone(&gone));
        assert!(!is_gone(&anyhow::anyhow!(
            "gh issue view 12: connection refused"
        )));
    }

    #[test]
    fn names_image_formats_by_their_first_bytes() {
        assert_eq!(image_extension(b"\x89PNG\r\n\x1a\n"), Some("png"));
        assert_eq!(image_extension(&[0xff, 0xd8, 0xff, 0xe0]), Some("jpg"));
        assert_eq!(image_extension(b"GIF89a"), Some("gif"));
        assert_eq!(image_extension(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(image_extension(b"RIFF\0\0\0\0WAVEfmt "), None);
        assert_eq!(image_extension(b"<!DOCTYPE html>"), None);
        assert_eq!(image_extension(b""), None);
    }
}
