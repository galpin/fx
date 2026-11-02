use crate::git::git;
use anyhow::{Context, Result, bail};
use std::env;
use std::fmt;
use std::fs::{self, File, TryLockError};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};

pub struct Project {
    pub root: PathBuf,
    // As gh names it: `owner/name`, or `host/owner/name` off github.com.
    pub repo: String,
    pub home: PathBuf,
}

impl Project {
    pub fn find() -> Result<Self> {
        let root = git(Path::new("."), &["rev-parse", "--show-toplevel"])
            .context("fx must run inside a git repository")?;
        let origin = git(Path::new(&root), &["remote", "get-url", "origin"])
            .context("this repository has no `origin`; fx needs one on GitHub. Run `git remote add origin <url>`")?;
        Ok(Project {
            root: PathBuf::from(root),
            repo: repo_from_url(&origin)?,
            home: home()?,
        })
    }

    pub fn dir(&self) -> PathBuf {
        self.home.join(self.repo.replace('/', "__"))
    }

    pub fn worktree(&self, issue: u64) -> PathBuf {
        self.dir().join("worktrees").join(issue.to_string())
    }

    // `issue` is an issue's number, or the key of an exploration that has none yet.
    pub fn transcripts(&self, issue: impl fmt::Display) -> PathBuf {
        self.dir().join("transcripts").join(issue.to_string())
    }

    pub fn transcript(&self, issue: impl fmt::Display, name: &str) -> Result<PathBuf> {
        let dir = self.transcripts(issue);
        fs::create_dir_all(&dir)?;
        Ok(dir.join(format!("{name}.log")))
    }

    fn lock_file(&self, issue: u64) -> Result<PathBuf> {
        let dir = self.dir().join("locks");
        fs::create_dir_all(&dir)?;
        Ok(dir.join(format!("{issue}.lock")))
    }

    // Holds #issue's lock for as long as the returned file lives. The OS lets go when the process
    // dies, so a crash leaves no stale lock.
    pub fn lock(&self, issue: u64) -> Result<File> {
        let mut file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.lock_file(issue)?)?;
        match file.try_lock() {
            Ok(()) => {
                file.set_len(0)?;
                file.rewind()?;
                write!(file, "{}", std::process::id())?;
                Ok(file)
            }
            Err(TryLockError::WouldBlock) => {
                let mut pid = String::new();
                file.read_to_string(&mut pid)?;
                bail!(
                    "process {} is already driving #{issue}; wait for it or stop it",
                    pid.trim()
                )
            }
            Err(TryLockError::Error(e)) => Err(e.into()),
        }
    }

    pub fn driven(&self, issue: u64) -> bool {
        let Ok(path) = self.lock_file(issue) else {
            return false;
        };
        File::open(path).is_ok_and(|f| matches!(f.try_lock_shared(), Err(TryLockError::WouldBlock)))
    }
}

fn home() -> Result<PathBuf> {
    let home = match env::var_os("FACTORY_HOME") {
        Some(home) => PathBuf::from(home),
        None => PathBuf::from(env::var_os("HOME").context("HOME is not set")?).join(".factory"),
    };
    fs::create_dir_all(&home)?;
    Ok(home)
}

pub fn repo_from_url(url: &str) -> Result<String> {
    let path = url.trim_end_matches('/').trim_end_matches(".git");
    let parts: Vec<&str> = path.rsplit(['/', ':']).take(2).collect();
    let [name, owner] = parts.as_slice() else {
        bail!("origin `{url}` is not a GitHub repository URL");
    };
    if name.is_empty() || owner.is_empty() {
        bail!("origin `{url}` is not a GitHub repository URL");
    }
    // The host follows any scheme and user, and ends at the first `/`, or `:` before a port or path.
    let rest = path.split_once("://").map_or(path, |(_, rest)| rest);
    let rest = match rest.split_once('@') {
        Some((user, rest)) if !user.contains('/') => rest,
        _ => rest,
    };
    let host = rest.split(['/', ':']).next().unwrap_or_default();
    Ok(match host {
        "github.com" | "" => format!("{owner}/{name}"),
        _ if !host.contains('.') => format!("{owner}/{name}"),
        _ => format!("{host}/{owner}/{name}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_repository_from_origin() {
        for (url, repo) in [
            ("https://github.com/galpin/factory.git", "galpin/factory"),
            ("git@github.com:galpin/factory.git", "galpin/factory"),
            ("ssh://git@github.com/galpin/factory", "galpin/factory"),
            (
                "https://ghe.example.com/team/app.git",
                "ghe.example.com/team/app",
            ),
            ("/tmp/local/origin", "local/origin"),
        ] {
            assert_eq!(repo_from_url(url).unwrap(), repo, "{url}");
        }
    }

    #[test]
    fn checking_the_lock_leaves_it_free() {
        // Alone in a process of its own, since a process another test forks holds the lock until
        // it execs.
        if env::var_os("FX_LOCK_ALONE").is_none() {
            let out = std::process::Command::new(env::current_exe().unwrap())
                .args([
                    "--exact",
                    "project::tests::checking_the_lock_leaves_it_free",
                ])
                .env("FX_LOCK_ALONE", "1")
                .output()
                .unwrap();
            let shown = String::from_utf8_lossy(&out.stdout);
            assert!(
                out.status.success() && shown.contains("1 passed"),
                "{shown}"
            );
            return;
        }
        let project = Project {
            root: PathBuf::new(),
            repo: "o/lock".into(),
            home: env::temp_dir().join(format!("fx-lock-{}", std::process::id())),
        };
        assert!(!project.driven(1));
        let held = project.lock(1).unwrap();
        assert!(project.driven(1));
        assert!(
            project
                .lock(1)
                .unwrap_err()
                .to_string()
                .contains("already driving #1")
        );
        drop(held);
        assert!(!project.driven(1));
        fs::remove_dir_all(&project.home).unwrap();
    }
}
