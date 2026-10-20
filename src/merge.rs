use crate::drive::{Steps, commit, conventional, shell, tail};
use crate::gh::Phase;
use crate::git::git;
use crate::log::Event;
use crate::out;
use anyhow::{Context, Result, bail};
use std::fs;
use std::process::Command;

impl Steps<'_> {
    pub(crate) fn merge(&self) -> Result<bool> {
        self.label(Phase::ReadyToMerge, true)?;
        let spent: f64 = self
            .ctx
            .log
            .costs()?
            .iter()
            .filter(|c| c.issue == self.number)
            .map(|c| c.usd)
            .sum();
        out::done(&format!("#{} is ready to merge · ${spent:.2}", self.number));
        let Some(mut message) = self.change.message.clone() else {
            bail!("#{} has no commit message yet", self.number);
        };
        loop {
            out::step(message.lines().next().unwrap_or_default());
            match out::choose("Merge?", &["yes", "edit message", "later"]) {
                Some('y') => return self.land(&message),
                Some('e') => match edit(&message)? {
                    Some(edited) => match conventional(&edited) {
                        Ok(()) => message = edited,
                        Err(why) => out::failed(&format!("not a Conventional Commit: {why}")),
                    },
                    None => out::detail("the message is unchanged"),
                },
                _ => return self.later("is ready to merge; `fx merge` lands it"),
            }
        }
    }

    // Rebases, checks again, and lands the change as one commit. Returns true when the checks
    // failed after the rebase, so the change goes back to be fixed.
    fn land(&self, message: &str) -> Result<bool> {
        let worktree = self.worktree();
        let root = &self.ctx.project.root;
        let base = &self.change.base;
        if git(&worktree, &["rebase", "-q", base]).is_err() {
            out::waiting(&format!(
                "the change conflicts with {base}; a builder resolves it"
            ));
            let goal = format!(
                "Rebasing this branch onto `{base}` stopped on conflicts. Resolve each conflict keeping both sides' intent, `git add` the files, and run `git rebase --continue` until the rebase is done."
            );
            self.build(Some(&goal), self.change.tier)?;
            if git(&worktree, &["rev-parse", "-q", "--verify", "REBASE_HEAD"]).is_ok() {
                let _ = git(&worktree, &["rebase", "--abort"]);
                return self.fail(&format!(
                    "the change conflicts with {base}, and the builder could not resolve it"
                ));
            }
        }
        let checked = self.run_checks()?;
        if matches!(
            checked,
            Event::Checked {
                failed: Some(_),
                ..
            }
        ) {
            self.ctx.log.append(self.number, checked)?;
            return Ok(true);
        }
        if let Some(proposal) = &self.change.proposal
            && worktree.join("openspec/changes").join(proposal).is_dir()
        {
            let (ok, output) = shell(&worktree, &format!("openspec archive '{proposal}' -y"))?;
            if !ok {
                bail!("archiving the proposal failed:\n{}", tail(&output, 2000));
            }
            commit(&worktree, &format!("chore(openspec): archive {proposal}"))?;
        }
        let old = git(root, &["rev-parse", &format!("refs/heads/{base}")])?;
        let tree = git(&worktree, &["rev-parse", "HEAD^{tree}"])?;
        let message = format!("{}\n\nFixes #{}", message.trim(), self.number);
        let squashed = git(
            &worktree,
            &["commit-tree", &tree, "-p", &old, "-m", &message],
        )?;
        let checked_out = git(root, &["symbolic-ref", "--short", "-q", "HEAD"]).ok();
        if checked_out.as_deref() == Some(base.as_str()) {
            git(root, &["merge", "-q", "--ff-only", &squashed]).with_context(|| {
                format!(
                    "your checkout of {base} has edits in the way; commit or stash them, then run `fx merge {}`",
                    self.number
                )
            })?;
        } else {
            git(
                root,
                &["update-ref", &format!("refs/heads/{base}"), &squashed, &old],
            )?;
        }
        self.ctx.log.append(
            self.number,
            Event::Merged {
                commit: squashed.clone(),
            },
        )?;
        let _ = git(
            root,
            &["worktree", "remove", "--force", &worktree.to_string_lossy()],
        );
        let _ = git(root, &["branch", "-D", &self.change.branch]);
        self.label(Phase::Merged, false)?;
        out::done(&format!(
            "merged #{} as {} on {base}; push when you're ready",
            self.number,
            &squashed[..squashed.len().min(9)]
        ));
        Ok(false)
    }
}

// Opens the message in $EDITOR; None when nobody can edit it.
fn edit(message: &str) -> Result<Option<String>> {
    if !out::can_ask() || std::env::var_os("FACTORY_YES").is_some() {
        return Ok(None);
    }
    let path = std::env::temp_dir().join(format!("fx-message-{}.txt", std::process::id()));
    fs::write(&path, message)?;
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vi".into());
    let status = Command::new("sh")
        .arg("-c")
        .arg(format!("{editor} \"$1\""))
        .arg("sh")
        .arg(&path)
        .status()?;
    let edited = fs::read_to_string(&path)?;
    let _ = fs::remove_file(&path);
    Ok(status.success().then(|| edited.trim().to_string()))
}
