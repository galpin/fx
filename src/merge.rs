use crate::Ctx;
use crate::change::Next;
use crate::drive::{
    CHECK_OUTPUT, Steps, append_transcript, commit, current, remove_worktree, shell, spent, tail,
};
use crate::gh::{Merge, Phase};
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
        self.mark_pull(true);
        loop {
            out::step(message.lines().next().unwrap_or_default());
            self.show_pull();
            let answer = if self.answers.merge {
                Some('y')
            } else {
                self.confirm("Merge?", &["yes", "edit message", "revise", "later"])
            };
            match answer {
                Some('y') => return self.land(&message),
                Some('e') => match out::exclusive(|| edit(self.number, &message))? {
                    Some(edited) => match self.set_message(edited) {
                        Ok(kept) => message = kept,
                        Err(why) => out::failed(&format!("{why}")),
                    },
                    None => out::detail("the message is unchanged"),
                },
                Some('r') => {
                    let carry_on = self.revise()?;
                    if carry_on {
                        self.mark_pull(false);
                    }
                    return Ok(carry_on);
                }
                _ => {
                    return self.stop(&format!(
                        "is ready to merge; `fx merge {0} --yes` lands it",
                        self.number
                    ));
                }
            }
        }
    }

    // Returns true when the change goes back to be fixed: a conflict or a failed check.
    pub(crate) fn land(&self, message: &str) -> Result<bool> {
        if self.change.next != Next::Merging {
            self.ctx.log.append(self.number, Event::MergeStarted)?;
        }
        self.land_from_fetch(message, true)
    }

    // A pull request that is behind its base, or conflicts with it, goes back through here once.
    fn land_from_fetch(&self, message: &str, rerun_allowed: bool) -> Result<bool> {
        let worktree = self.worktree();
        let root = &self.ctx.project.root;
        let (base, branch) = (&self.change.base, &self.change.branch);
        let n = self.number;
        let gh_hint = format!(
            "check that `gh` is signed in (`gh auth login`) and can reach the repository, then run `fx merge {n}`"
        );
        let pull = self.ctx.gh.pull(branch).with_context(|| gh_hint.clone())?;
        if let Some(commit) = pull.as_ref().and_then(|p| p.merged()) {
            return self.finish(commit);
        }
        if let Some(closed) = pull.as_ref().filter(|p| p.state == "CLOSED") {
            bail!(
                "{} was closed without merging; reopen it on GitHub, or drop the change with `fx drop {n}`",
                closed.url
            );
        }
        git(root, &["fetch", "-q", "origin", base]).with_context(|| {
            format!("fetching {base} from origin failed; check the remote and your access, then run `fx merge {n}`")
        })?;
        // Everything below is measured against this one commit, so work that lands on the base
        // meanwhile is never undone.
        let old = git(root, &["rev-parse", "FETCH_HEAD"])?;
        if git(&worktree, &["rebase", "-q", &old]).is_err() {
            if !rebase_in_progress(&worktree) {
                bail!(
                    "rebasing #{n}'s branch onto {base} failed; look in {}",
                    worktree.display()
                );
            }
            out::waiting(&format!(
                "the change conflicts with {base}; a builder resolves it"
            ));
            let proposal = self
                .change
                .proposal
                .as_deref()
                .expect("a change ready to merge has its proposal");
            let goal = format!(
                "Rebasing this branch onto `{base}` stopped on conflicts. Resolve each conflict keeping both sides' intent, `git add` the files, and run `git rebase --continue` until the rebase is done. If `{base}` changed a spec under `openspec/specs` that this change also modifies, refresh the delta under `openspec/changes/{proposal}/specs` so it carries the base's text and scenarios."
            );
            self.build(Some(&goal), self.change.tier)?;
            if rebase_in_progress(&worktree) {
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
            let transcript = self.ctx.project.transcript(n, "checks")?;
            if let Some(failed) = archive(&worktree, &transcript, proposal)? {
                self.ctx.log.append(n, failed)?;
                return Ok(true);
            }
            commit(&worktree, &format!("chore(openspec): archive {proposal}"))?;
        }
        let full = format!("{}\n\nFixes #{n}", message.trim());
        git(
            &worktree,
            &["push", "-q", "--force-with-lease", "origin", branch],
        )
        .with_context(|| {
            format!("pushing {branch} to origin failed; check that you can push to it, then run `fx merge {n}`")
        })?;
        let pull = match pull {
            Some(pull) => pull,
            None => {
                let opened = self
                    .ctx
                    .gh
                    .open_pull(branch, base, &full, false)
                    .with_context(|| gh_hint.clone())?;
                self.ctx.log.append(
                    n,
                    Event::PullOpened {
                        url: opened.url.clone(),
                    },
                )?;
                opened
            }
        };
        if pull.is_draft {
            self.ctx
                .gh
                .ready_pull(&pull, true)
                .with_context(|| gh_hint.clone())?;
        }
        let merged = match self.ctx.gh.merge_pull(&pull, &full).with_context(|| {
            format!(
                "GitHub would not merge {}; satisfy what it asks (reviews, checks), or merge it there, then run `fx merge {n}`",
                pull.url
            )
        })? {
            Merge::Done(merged) => merged,
            Merge::Behind | Merge::Conflict if rerun_allowed => {
                return self.land_from_fetch(message, false);
            }
            Merge::Behind | Merge::Conflict => bail!(
                "{} is still out of step with {base} after a second try; run `fx merge {n}`",
                pull.url
            ),
        };
        match merged.merged() {
            Some(commit) => self.finish(commit),
            None => {
                out::waiting(&format!(
                    "{} is {} on GitHub, not merged; once it has merged, run `fx merge {n}`",
                    merged.url,
                    merged.state.to_lowercase()
                ));
                Ok(false)
            }
        }
    }

    fn finish(&self, commit: &str) -> Result<bool> {
        let (root, base, branch) = (
            &self.ctx.project.root,
            &self.change.base,
            &self.change.branch,
        );
        self.ctx.log.append(
            self.number,
            Event::Merged {
                commit: commit.to_string(),
            },
        )?;
        if let Err(e) = remove_worktree(self.ctx, self.number, branch) {
            out::failed(&format!("the change merged, but its worktree stays: {e:#}"));
        }
        self.label(Phase::Merged, false)?;
        let _ = git(root, &["push", "-q", "origin", "--delete", branch]);
        out::done(&format!(
            "merged #{} as {} on {base}",
            self.number,
            &commit[..commit.len().min(9)],
        ));
        if let Err(e) = catch_up(root, base) {
            out::failed(&format!(
                "the change merged, but your {base} is not up to date; run `git pull`: {e:#}"
            ));
        }
        Ok(false)
    }
}

// Pushes the change's branch so the pull request on GitHub shows the work so far, and opens it as a
// draft the first time, once the change is proposed. GitHub being out of reach never stops a change.
pub(crate) fn publish(ctx: &Ctx, number: u64, title: &str) -> Result<()> {
    let events = ctx.log.events(number)?;
    let Some(change) =
        current(ctx, &events).filter(|c| c.proposal.is_some() && !matches!(c.next, Next::Gone))
    else {
        return Ok(());
    };
    let (branch, base) = (&change.branch, &change.base);
    let pushed = git(
        &ctx.project.worktree(number),
        &["push", "-q", "--force-with-lease", "origin", branch],
    );
    let opened = pushed.and_then(|_| {
        if change.pull.is_some() {
            return Ok(None);
        }
        let message = format!("#{number} {title}\n\n{}\n\nFixes #{number}", change.summary);
        let found = ctx.gh.pull(branch)?.filter(|p| p.state == "OPEN");
        match found {
            Some(pull) => Ok(Some(pull)),
            None => ctx.gh.open_pull(branch, base, &message, true).map(Some),
        }
    });
    match opened {
        Ok(Some(pull)) => {
            ctx.log.append(
                number,
                Event::PullOpened {
                    url: pull.url.clone(),
                },
            )?;
            out::detail(&format!("draft pull request: {}", pull.url));
        }
        Ok(None) => {}
        Err(e) => out::failed(&format!(
            "the pull request on GitHub is not up to date; check `origin` and `gh auth login`, and the next step tries again: {e:#}"
        )),
    }
    Ok(())
}

impl Steps<'_> {
    // A draft means the bots are still working, so the pull request is ready only while the change
    // waits at `Merge?`. GitHub being out of reach never stops the change.
    pub(crate) fn mark_pull(&self, ready: bool) {
        if self.change.pull.is_none() {
            return;
        }
        let marked = self
            .ctx
            .gh
            .pull(&self.change.branch)
            .and_then(|found| match found {
                Some(pull) if pull.state == "OPEN" && pull.is_draft == ready => {
                    self.ctx.gh.ready_pull(&pull, ready)
                }
                _ => Ok(()),
            });
        if let Err(e) = marked {
            out::failed(&format!(
                "could not mark the pull request {} on GitHub; check `gh auth login`: {e:#}",
                if ready { "ready" } else { "a draft" }
            ));
        }
    }

    pub(crate) fn show_pull(&self) {
        if let Some(url) = &self.change.pull {
            out::detail(&format!("pull request: {url}"));
        }
    }

    pub(crate) fn confirm(&self, question: &str, choices: &[&str]) -> Option<char> {
        let Some(url) = &self.change.pull else {
            return out::choose(question, choices);
        };
        let mut choices = choices.to_vec();
        choices.insert(1, "open");
        loop {
            match out::choose(question, &choices) {
                Some('o') => {
                    if let Err(e) = self.ctx.gh.browse_pull(url) {
                        out::failed(&format!("could not open the pull request: {e:#}"));
                    }
                }
                answer => return answer,
            }
        }
    }
}

// A refused archive is a failed check, so a builder fixes the delta from openspec's output.
fn archive(worktree: &Path, transcript: &Path, proposal: &str) -> Result<Option<Event>> {
    let command = format!("openspec archive '{proposal}' -y");
    let (ok, output) = shell(worktree, &command)?;
    append_transcript(transcript, &command, &output)?;
    Ok((!ok).then(|| Event::Checked {
        failed: Some("archive".into()),
        output: tail(&output, CHECK_OUTPUT),
    }))
}

// Not REBASE_HEAD: git can leave that behind once a rebase has finished.
fn rebase_in_progress(worktree: &Path) -> bool {
    ["rebase-merge", "rebase-apply"].iter().any(|name| {
        git(worktree, &["rev-parse", "--git-path", name])
            .is_ok_and(|path| worktree.join(path).is_dir())
    })
}

// Brings the local base up to date with origin without overwriting anything of the person's.
fn catch_up(root: &Path, base: &str) -> Result<()> {
    if git(root, &["symbolic-ref", "--short", "-q", "HEAD"])
        .ok()
        .as_deref()
        == Some(base)
    {
        git(root, &["fetch", "-q", "origin", base])?;
        git(root, &["merge", "-q", "--ff-only", "FETCH_HEAD"])?;
    } else {
        git(root, &["fetch", "-q", "origin", &format!("{base}:{base}")])?;
    }
    Ok(())
}

// Opens the message in $EDITOR; None when nobody can edit it.
fn edit(number: u64, message: &str) -> Result<Option<String>> {
    if !out::can_ask() || std::env::var_os("FACTORY_YES").is_some() {
        return Ok(None);
    }
    let path = std::env::temp_dir().join(format!("fx-message-{}-{number}.txt", std::process::id()));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_archive_is_a_failed_archive_check() {
        let dir = std::env::temp_dir().join(format!("fx-merge-archive-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let transcript = dir.join("checks.log");
        let event = archive(&dir, &transcript, "fix-x").unwrap();
        assert!(
            fs::read_to_string(&transcript)
                .unwrap()
                .starts_with("$ openspec archive")
        );
        assert!(matches!(
            &event,
            Some(Event::Checked { failed: Some(name), output })
                if name.as_str() == "archive" && !output.is_empty()
        ));
    }
}
