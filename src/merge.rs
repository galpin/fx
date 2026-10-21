use crate::drive::{Steps, commit, conventional, remove_worktree, shell, spent, tail};
use crate::gh::Phase;
use crate::git::git;
use crate::log::Event;
use crate::out;
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;
use std::process::Command;

impl Steps<'_> {
    pub(crate) fn merge(&self) -> Result<bool> {
        self.label(Phase::ReadyToMerge, true)?;
        let spent = spent(self.ctx, self.number)?;
        out::done(&format!("#{} is ready to merge · ${spent:.2}", self.number));
        let mut message = self
            .change
            .message
            .clone()
            .expect("a change ready to merge has its message");
        loop {
            out::step(message.lines().next().unwrap_or_default());
            match out::choose("Merge?", &["yes", "edit message", "revise", "later"]) {
                Some('y') => return self.land(&message),
                Some('e') => match edit(&message)? {
                    Some(edited) => match conventional(&edited) {
                        Ok(()) => {
                            self.ctx.log.append(
                                self.number,
                                Event::Messaged {
                                    message: edited.clone(),
                                },
                            )?;
                            message = edited;
                        }
                        Err(why) => out::failed(&format!("not a Conventional Commit: {why}")),
                    },
                    None => out::detail("the message is unchanged"),
                },
                Some('r') => return self.revise(),
                _ => return self.later("is ready to merge; `fx merge` lands it"),
            }
        }
    }

    // Returns true when the change goes back to be fixed: a conflict or a failed check.
    fn land(&self, message: &str) -> Result<bool> {
        let worktree = self.worktree();
        let root = &self.ctx.project.root;
        let base = &self.change.base;
        if let Some(elsewhere) = checked_out_elsewhere(root, base)? {
            bail!(
                "{base} is checked out in {elsewhere}; check it out here or switch that worktree off it, then run `fx merge {}`",
                self.number
            );
        }
        // Everything below is measured against this one commit, so work that lands on the base
        // meanwhile is never undone.
        let old = git(root, &["rev-parse", &format!("refs/heads/{base}")])?;
        if git(&worktree, &["diff", "--quiet", &old, "HEAD"]).is_ok() {
            // A merge that moved the base then stopped before recording it.
            return self.finish(&old);
        }
        if git(&worktree, &["rebase", "-q", &old]).is_err() {
            if git(&worktree, &["rev-parse", "-q", "--verify", "REBASE_HEAD"]).is_err() {
                bail!(
                    "rebasing #{}'s branch onto {base} failed; look in {}",
                    self.number,
                    worktree.display()
                );
            }
            out::waiting(&format!(
                "the change conflicts with {base}; a builder resolves it"
            ));
            let goal = format!(
                "Rebasing this branch onto `{base}` stopped on conflicts. Resolve each conflict keeping both sides' intent, `git add` the files, and run `git rebase --continue` until the rebase is done."
            );
            self.build(Some(&goal), self.change.tier)?;
            if git(&worktree, &["rev-parse", "-q", "--verify", "REBASE_HEAD"]).is_ok() {
                let _ = git(&worktree, &["rebase", "--abort"]);
                return self.later(&format!(
                    "conflicts with {base} and the builder could not resolve it; rebase {} by hand, then run `fx merge`",
                    worktree.display()
                ));
            }
            return Ok(true);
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
        let message = format!("{}\n\nFixes #{}", message.trim(), self.number);
        let retry = format!("fx merge {}", self.number);
        let squashed = land_commit(root, &worktree, base, &old, &message, &retry)?;
        self.finish(&squashed)
    }

    fn finish(&self, commit: &str) -> Result<bool> {
        self.ctx.log.append(
            self.number,
            Event::Merged {
                commit: commit.to_string(),
            },
        )?;
        if let Err(e) = remove_worktree(self.ctx, self.number, &self.change.branch) {
            out::failed(&format!("the change merged, but its worktree stays: {e:#}"));
        }
        self.label(Phase::Merged, false)?;
        out::done(&format!(
            "merged #{} as {} on {}; push when you're ready",
            self.number,
            &commit[..commit.len().min(9)],
            self.change.base
        ));
        Ok(false)
    }
}

// Commits the worktree's tree as one commit on `base`, whose tip must still be `old`, and moves
// `base` to it. `retry` is the command to run again when something is in the way.
pub(crate) fn land_commit(
    root: &Path,
    worktree: &Path,
    base: &str,
    old: &str,
    message: &str,
    retry: &str,
) -> Result<String> {
    if git(worktree, &["merge-base", "--is-ancestor", old, "HEAD"]).is_err() {
        bail!("the branch no longer starts from {base}; run `{retry}` again");
    }
    let tree = git(worktree, &["rev-parse", "HEAD^{tree}"])?;
    let squashed = git(worktree, &["commit-tree", &tree, "-p", old, "-m", message])?;
    let checked_out = git(root, &["symbolic-ref", "--short", "-q", "HEAD"]).ok();
    if checked_out.as_deref() == Some(base) {
        git(root, &["merge", "-q", "--ff-only", &squashed]).with_context(|| {
            format!(
                "your checkout of {base} has edits in the way, or {base} moved; commit or stash them, then run `{retry}`"
            )
        })?;
    } else {
        git(
            root,
            &["update-ref", &format!("refs/heads/{base}"), &squashed, old],
        )
        .with_context(|| format!("{base} moved during the merge; run `{retry}` again"))?;
    }
    Ok(squashed)
}

// The path of another worktree that has `branch` checked out, if any.
fn checked_out_elsewhere(root: &Path, branch: &str) -> Result<Option<String>> {
    let list = git(root, &["worktree", "list", "--porcelain"])?;
    let wanted = format!("branch refs/heads/{branch}");
    let root = std::fs::canonicalize(root)?;
    Ok(list.split("\n\n").find_map(|entry| {
        let path = entry.lines().next()?.strip_prefix("worktree ")?;
        let here = std::fs::canonicalize(path).ok()? == root;
        (!here && entry.lines().any(|l| l == wanted)).then(|| path.to_string())
    }))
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
