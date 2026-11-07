use crate::acp;
use crate::bot::{self, Ended, Job, Report};
use crate::drive::{commit_paths, shell, tail};
use crate::gh::{NEEDS_YOU, Phase};
use crate::git::git;
use crate::report::{self as reports, Found, Kind, Outcome, Role, Stage};
use crate::settings::JSONC;
use crate::{Ctx, out, roles};
use anyhow::{Context, Result, bail};
use jsonc_parser::cst::{CstInputValue, CstObject, CstRootNode};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

const BRANCH: &str = "fx/setup";
const SKILL: &str = "verify";
const SKILL_DIR: &str = ".claude/skills/verify";
const FX_SKILL: &str = "fx";
const FX_SKILL_DIR: &str = ".claude/skills/fx";
const AGENTS: &str = "AGENTS.md";
const AGENTS_POINTER: &str =
    "This repository builds with fx.\nBefore changing code, read `.claude/skills/fx/SKILL.md`.\n";
const MESSAGE: &str = "chore: set up factory";
const SETTINGS: &str = ".factory/settings.jsonc";
const FAILURE_OUTPUT: usize = 2000;

impl Report for reports::Checks {
    fn check(&self) -> Result<(), String> {
        if self.checks.is_empty() {
            return Err("`checks` is empty; propose at least one".into());
        }
        for (at, check) in self.checks.iter().enumerate() {
            if check.name.trim().is_empty() || check.command.trim().is_empty() {
                return Err("every check needs a name and a command".into());
            }
            if self.checks[..at].iter().any(|c| c.name == check.name) {
                return Err(format!("two checks are named `{}`", check.name));
            }
        }
        Ok(())
    }

    fn ended(&self) -> Ended {
        Ended::plain(Outcome::Done, format!("found {} checks", self.checks.len()))
    }
}

#[derive(Debug, PartialEq)]
struct Missing {
    checks: bool,
    openspec: bool,
    labels: Vec<(String, &'static str)>,
    rename: Vec<(&'static str, &'static str)>,
    verify: bool,
    fx_skill: bool,
}

const RENAMED_LABELS: [(&str, &str); 2] = [
    ("fx: shaping", "fx: proposing"),
    ("fx: split", "fx: parent"),
];

impl Missing {
    fn find(ctx: &Ctx, existing: &[String]) -> Self {
        let repository = ctx
            .settings
            .layers
            .iter()
            .find(|l| l.name == "repository")
            .map(|l| &l.value);
        Missing::of(&ctx.project.root, repository, existing)
    }

    fn of(root: &Path, repository: Option<&Value>, existing: &[String]) -> Self {
        let has = |key: &str| repository.and_then(|v| v.get(key));
        let exists = |name: &str| existing.iter().any(|e| e.eq_ignore_ascii_case(name));
        let rename: Vec<_> = RENAMED_LABELS
            .into_iter()
            .filter(|(old, new)| exists(old) && !exists(new))
            .collect();
        Missing {
            checks: !has("checks")
                .and_then(Value::as_object)
                .is_some_and(|c| !c.is_empty()),
            openspec: !root.join("openspec").is_dir(),
            labels: wanted_labels()
                .into_iter()
                .filter(|(name, _)| {
                    !exists(name) && !rename.iter().any(|(_, new)| new.eq_ignore_ascii_case(name))
                })
                .collect(),
            rename,
            verify: has("verify").is_none(),
            fx_skill: has("fxSkill").is_none(),
        }
    }

    fn none(&self) -> bool {
        !self.checks
            && !self.openspec
            && self.labels.is_empty()
            && self.rename.is_empty()
            && !self.verify
            && !self.fx_skill
    }
}

fn wanted_labels() -> Vec<(String, &'static str)> {
    let kinds = Kind::ALL.map(|k| (k.label().to_string(), "ededed"));
    let phases = Phase::ALL.map(|p| (p.label().to_string(), p.colour()));
    phases
        .into_iter()
        .chain([(NEEDS_YOU.to_string(), "e99695")])
        .chain(kinds)
        .collect()
}

#[derive(Default)]
struct Accepted {
    setup: Option<String>,
    checks: Option<Vec<Found>>,
    openspec: bool,
    // Some(false) when the person declined the verify skill, None when it wasn't written.
    verify: Option<bool>,
    fx_skill: Option<bool>,
}

impl Accepted {
    fn anything(&self) -> bool {
        self.checks.is_some() || self.openspec || self.verify.is_some() || self.fx_skill.is_some()
    }
}

enum Setup {
    Landed,
    Kept,
    Discarded,
}

struct Worktree {
    path: PathBuf,
    base: String,
    made: bool,
    committed: bool,
}

impl Worktree {
    fn new(ctx: &Ctx) -> Result<Self> {
        let base = git(&ctx.project.root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
        if base == "HEAD" {
            bail!("your checkout is not on a branch; check one out to set factory up on");
        }
        Ok(Worktree {
            path: ctx.project.dir().join("worktrees").join("setup"),
            base,
            made: false,
            committed: false,
        })
    }

    fn remove(&self, root: &Path) -> Result<()> {
        git(root, &["worktree", "prune"])?;
        if self.path.exists() {
            git(
                root,
                &[
                    "worktree",
                    "remove",
                    "--force",
                    &self.path.to_string_lossy(),
                ],
            )?;
        }
        let _ = git(root, &["branch", "-D", BRANCH]);
        Ok(())
    }

    // Takes up a setup an earlier run committed and left to land. A branch with no commit is from
    // a run that was killed before it got that far.
    fn resume(&mut self, root: &Path) -> Result<bool> {
        let branch = format!("refs/heads/{BRANCH}");
        if git(root, &["rev-parse", "--verify", "-q", &branch]).is_err() {
            return Ok(false);
        }
        let ahead = git(
            root,
            &["rev-list", "--count", &format!("{}..{branch}", self.base)],
        )?;
        if ahead == "0" {
            self.remove(root)?;
            return Ok(false);
        }
        if !self.path.exists() {
            git(root, &["worktree", "prune"])?;
            git(
                root,
                &[
                    "worktree",
                    "add",
                    "-q",
                    &self.path.to_string_lossy(),
                    BRANCH,
                ],
            )?;
        }
        self.made = true;
        self.committed = true;
        Ok(true)
    }

    fn get(&mut self, ctx: &Ctx, setup: &str) -> Result<&Path> {
        if !self.made {
            self.add(&ctx.project.root)?;
            run_setup(&self.path, setup)?;
        }
        Ok(&self.path)
    }

    fn add(&mut self, root: &Path) -> Result<()> {
        if !self.made {
            git(
                root,
                &[
                    "worktree",
                    "add",
                    "-q",
                    "-b",
                    BRANCH,
                    &self.path.to_string_lossy(),
                    &self.base,
                ],
            )?;
            self.made = true;
        }
        Ok(())
    }
}

fn run_setup(dir: &Path, setup: &str) -> Result<()> {
    if setup.trim().is_empty() {
        return Ok(());
    }
    out::step(&format!("setting up the worktree: {setup}"));
    let (ok, output) = shell(dir, setup)?;
    if !ok {
        bail!(
            "setup `{setup}` failed in a clean worktree:\n{}\nFix the command, then run `fx init` again.",
            tail(&output, FAILURE_OUTPUT)
        );
    }
    Ok(())
}

pub fn init(ctx: &Ctx) -> Result<()> {
    let root = &ctx.project.root;
    if git(root, &["rev-parse", "--verify", "-q", "HEAD"]).is_err() {
        bail!("this repository has no commit yet; make a first commit, then run `fx init`");
    }
    if !git(root, &["status", "--porcelain", "--", ".factory"])?.is_empty() {
        bail!(
            "`.factory` has changes that aren't committed; commit `.factory` first, then run `fx init`"
        );
    }
    environment(ctx)?;
    let mut worktree = Worktree::new(ctx)?;
    let missing = if worktree.resume(root)? {
        None
    } else {
        let missing = Missing::find(ctx, &ctx.gh.labels()?);
        if missing.none() {
            out::done("factory is set up; nothing to do");
            return Ok(());
        }
        Some(missing)
    };
    if !out::can_ask() {
        bail!("`fx init` asks you what to set up, so run it at a terminal");
    }
    let ended = match &missing {
        Some(missing) => setup(ctx, missing, &mut worktree),
        None => land(ctx, &worktree),
    };
    let keep = match ended {
        Ok(Setup::Kept) => true,
        Err(_) => worktree.committed,
        Ok(Setup::Landed | Setup::Discarded) => false,
    };
    if !keep {
        let _ = worktree.remove(root);
    }
    ended.map(|_| ())
}

fn environment(ctx: &Ctx) -> Result<()> {
    if !ctx.gh.signed_in() {
        bail!(
            "gh is not signed in; run `gh auth login` (install gh from https://cli.github.com first if it is missing)"
        );
    }
    if !ctx.gh.exists() {
        bail!(
            "gh cannot reach {} on GitHub; point `origin` at your repository with `git remote set-url origin <url>`, or sign in to its host with `gh auth login`",
            ctx.project.repo
        );
    }
    agent_starts(ctx)
}

fn agent_starts(ctx: &Ctx) -> Result<()> {
    let transcript = ctx.project.transcript(0, "init-agent")?;
    let (model, reply) =
        bot::first_model(ctx, bot::tier(ctx, Role::InitChecks), |agent, model, _| {
            acp::converse(
                agent,
                model,
                &ctx.project.root,
                &transcript,
                "Reply with the word ok.".into(),
                roles::get(Role::InitChecks).read_only,
                None,
                |_| None,
            )
        })?;
    reply.with_context(|| {
        format!("`{model}` started but did not answer; check the agent works on its own, or fix the tier's `models` with `fx settings`")
    })?;
    Ok(())
}

fn setup(ctx: &Ctx, missing: &Missing, worktree: &mut Worktree) -> Result<Setup> {
    let mut accepted = Accepted::default();
    if missing.checks {
        let (setup, checks) = find_checks(ctx, worktree)?;
        accepted.setup = Some(setup);
        accepted.checks = Some(checks);
    }
    let setup_command = accepted
        .setup
        .clone()
        .unwrap_or_else(|| ctx.settings.settings.setup.clone());

    if missing.openspec {
        if out::choose("Set up OpenSpec with `openspec init`?", &["yes", "no"]) != Some('y') {
            bail!(
                "factory needs OpenSpec to write and approve designs, so init stopped and wrote nothing; run `openspec init`, then `fx init`"
            );
        }
        let dir = worktree.get(ctx, &setup_command)?;
        let (ok, output) = shell(dir, "openspec init --tools none")?;
        if !ok {
            bail!(
                "`openspec init` failed:\n{}\nInstall it with `npm install -g @fission-ai/openspec`, then run `fx init` again.",
                tail(&output, FAILURE_OUTPUT)
            );
        }
        accepted.openspec = true;
        out::done("set up OpenSpec");
    }
    if !missing.labels.is_empty() || !missing.rename.is_empty() {
        let mut actions = Vec::new();
        if !missing.rename.is_empty() {
            actions.push(format!("rename {} old label", missing.rename.len()));
        }
        if !missing.labels.is_empty() {
            actions.push(format!("create {} missing labels", missing.labels.len()));
        }
        let question = format!("On GitHub, {}?", actions.join(" and "));
        if out::choose(&question, &["yes", "no"]) != Some('y') {
            let repo = &ctx.project.repo;
            let commands: Vec<String> = missing
                .rename
                .iter()
                .map(|(old, new)| format!("gh label edit '{old}' --repo {repo} --name '{new}'"))
                .chain(missing.labels.iter().map(|(name, colour)| {
                    format!("gh label create '{name}' --repo {repo} --color {colour}")
                }))
                .collect();
            bail!(
                "factory marks each issue's stage with labels on GitHub, so init stopped without changing them and wrote nothing. Change them, then run `fx init`:\n{}",
                commands.join("\n")
            );
        }
        for (old, new) in &missing.rename {
            ctx.gh.rename_label(old, new)?;
        }
        for (name, colour) in &missing.labels {
            ctx.gh.create_label(name, colour)?;
        }
        if !missing.rename.is_empty() {
            out::done(&format!("renamed {} labels", missing.rename.len()));
        }
        if !missing.labels.is_empty() {
            out::done(&format!("created {} labels", missing.labels.len()));
        }
    }
    if missing.verify {
        out::detail(
            "Without a verify skill your checks are the only proof a change works, and the proposer can't reproduce a bug in the real app.",
        );
        accepted.verify = if out::choose("Have the verifier write a verify skill?", &["yes", "no"])
            == Some('y')
        {
            let dir = worktree.get(ctx, &setup_command)?.to_path_buf();
            write_skill(ctx, &dir)?.then_some(true)
        } else {
            Some(false)
        };
    }
    if missing.fx_skill {
        out::detail("The fx skill teaches agents to build with fx, and what to leave to you.");
        accepted.fx_skill =
            if out::choose("Write the fx skill to .claude/skills/fx?", &["yes", "no"]) == Some('y')
            {
                let dir = worktree.get(ctx, &setup_command)?.to_path_buf();
                write_fx_skill(&dir)?;
                out::done("wrote the fx skill");
                Some(true)
            } else {
                Some(false)
            };
    }

    if !accepted.anything() {
        out::done("factory is set up");
        return Ok(Setup::Discarded);
    }
    worktree.add(&ctx.project.root)?;
    let dir = worktree.path.clone();
    write_settings(&dir.join(SETTINGS), &accepted)?;
    let mut paths = vec![SETTINGS];
    if accepted.openspec {
        paths.push("openspec");
    }
    if accepted.verify == Some(true) {
        paths.push(SKILL_DIR);
    }
    if accepted.fx_skill == Some(true) {
        paths.extend([FX_SKILL_DIR, AGENTS]);
    }
    commit_paths(&dir, MESSAGE, &paths)?;
    worktree.committed = true;
    land(ctx, worktree)
}

fn find_checks(ctx: &Ctx, worktree: &mut Worktree) -> Result<(String, Vec<Found>)> {
    out::step("reading the project to find its checks");
    let skills = bot::skill_list(ctx, Role::InitChecks)?;
    let job = Job {
        issue: 0,
        role: Role::InitChecks,
        stage: Stage::Init,
        tier: bot::tier(ctx, Role::InitChecks),
        cwd: &ctx.project.root,
        prompt: bot::render(
            &roles::get(Role::InitChecks).prompt,
            &[("repo", ctx.project.repo.as_str()), ("skills", &skills)],
        ),
        commit: None,
    };
    let found = match bot::run::<reports::Checks>(ctx, job)? {
        Ok(found) => found,
        Err(stuck) => bail!("{stuck}\nRun `fx init` again."),
    };
    for check in &found.checks {
        out::step(&format!("{}: {}", check.name, check.command));
        out::detail(&format!("found in {}", check.found));
    }
    let dir = worktree.get(ctx, &found.setup)?.to_path_buf();
    let mut on_failure = |check: &Found, output: &str| {
        out::failed(&format!("`{}` fails in a clean worktree:", check.name));
        out::step(&tail(output, FAILURE_OUTPUT));
        match out::choose("Fix it or drop it?", &["fix", "drop"]) {
            Some('f') => match out::ask(&format!("{} [{}]:", check.name, check.command)) {
                Some(command) if !command.is_empty() => Failure::Fix(command),
                _ => Failure::Stop,
            },
            Some('d') => Failure::Drop,
            _ => Failure::Stop,
        }
    };
    let mut setup = found.setup;
    let mut checks = run_checks(&dir, found.checks, &mut on_failure)?;
    loop {
        out::heading("The setup and checks");
        show(&setup, &checks);
        match out::choose("Use these?", &["yes", "edit"]) {
            Some('y') => break,
            Some('e') => {
                let before = setup.clone();
                edit(&mut setup, &mut checks, &mut |prompt| out::ask(prompt));
                if setup != before {
                    run_setup(&dir, &setup)?;
                }
                checks = run_checks(&dir, checks, &mut on_failure)?;
            }
            _ => bail!(
                "the setup and checks weren't confirmed, so nothing was written; run `fx init` again"
            ),
        }
    }
    if checks.is_empty() {
        bail!("no checks are left, and factory needs at least one; run `fx init` again");
    }
    Ok((setup, checks))
}

enum Failure {
    Fix(String),
    Drop,
    Stop,
}

fn run_checks(
    dir: &Path,
    checks: Vec<Found>,
    on_failure: &mut dyn FnMut(&Found, &str) -> Failure,
) -> Result<Vec<Found>> {
    let mut kept = Vec::new();
    'checks: for mut check in checks {
        loop {
            out::step(&format!("running {}", check.name));
            let (ok, output) = shell(dir, &check.command)?;
            if ok {
                kept.push(check);
                continue 'checks;
            }
            match on_failure(&check, &output) {
                Failure::Fix(command) => check.command = command,
                Failure::Drop => continue 'checks,
                Failure::Stop => bail!(
                    "`{}` fails in a clean worktree, so every change would fail it. Fix the project or the command, then run `fx init` again.",
                    check.name
                ),
            }
        }
    }
    Ok(kept)
}

fn show(setup: &str, checks: &[Found]) {
    if !setup.is_empty() {
        out::step(&format!("setup: {setup}"));
    }
    for check in checks {
        out::step(&format!("{}: {}", check.name, check.command));
    }
}

fn edited(current: &str, answer: &str) -> Option<String> {
    match answer.trim() {
        "" => Some(current.to_string()),
        "-" => None,
        new => Some(new.to_string()),
    }
}

fn edit(setup: &mut String, checks: &mut Vec<Found>, ask: &mut dyn FnMut(&str) -> Option<String>) {
    let mut line = |label: &str, current: &str| -> Option<String> {
        let answer = ask(&format!("{label} [{current}] (blank keeps, - drops):"));
        edited(current, &answer.unwrap_or_default())
    };
    *setup = line("setup", setup).unwrap_or_default();
    *checks = checks
        .iter()
        .filter_map(|check| {
            Some(Found {
                command: line(&check.name, &check.command)?,
                ..check.clone()
            })
        })
        .collect();
}

fn write_fx_skill(dir: &Path) -> Result<()> {
    let skill = crate::skills::bundled(FX_SKILL).context("the fx skill is not bundled")?;
    let target = dir.join(FX_SKILL_DIR);
    fs::create_dir_all(&target)?;
    fs::write(target.join("SKILL.md"), skill)?;
    let agents = dir.join(AGENTS);
    let text = fs::read_to_string(&agents).unwrap_or_default();
    if text.contains(AGENTS_POINTER) {
        return Ok(());
    }
    let gap = match text.as_str() {
        "" => "",
        t if t.ends_with("\n\n") => "",
        t if t.ends_with('\n') => "\n",
        _ => "\n\n",
    };
    fs::write(agents, format!("{text}{gap}{AGENTS_POINTER}"))?;
    Ok(())
}

fn write_skill(ctx: &Ctx, dir: &Path) -> Result<bool> {
    out::step("having the verifier write the verify skill");
    let skills = bot::skill_list(ctx, Role::InitVerifySkill)?;
    let job = Job {
        issue: 0,
        role: Role::InitVerifySkill,
        stage: Stage::Init,
        tier: bot::tier(ctx, Role::InitVerifySkill),
        cwd: dir,
        prompt: bot::render(
            &roles::get(Role::InitVerifySkill).prompt,
            &[("repo", ctx.project.repo.as_str()), ("skills", &skills)],
        ),
        commit: None,
    };
    match bot::run::<reports::Step>(ctx, job)? {
        Ok(step)
            if step.outcome == Outcome::Done && dir.join(SKILL_DIR).join("SKILL.md").is_file() =>
        {
            out::done("wrote the verify skill");
            Ok(true)
        }
        Ok(step) => {
            out::failed(&format!("no verify skill was written: {}", step.summary));
            Ok(false)
        }
        Err(stuck) => {
            out::failed(&stuck);
            Ok(false)
        }
    }
}

// Edits the file in place, so its comments and its own keys survive.
fn write_settings(path: &Path, accepted: &Accepted) -> Result<()> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let root = CstRootNode::parse(&text, &JSONC)
        .map_err(|e| anyhow::anyhow!("reading {}: {e}", path.display()))?;
    let file = root
        .object_value()
        .or_else(|| text.trim().is_empty().then(|| root.object_value_or_set()))
        .ok_or_else(|| anyhow::anyhow!("reading {}: not an object", path.display()))?;
    match accepted.setup.as_deref() {
        Some("") => {
            if let Some(prop) = file.get("setup") {
                prop.remove();
            }
        }
        Some(setup) => set(&file, "setup", setup.into()),
        None => {}
    }
    if let Some(checks) = &accepted.checks {
        let checks = checks
            .iter()
            .map(|c| (c.name.clone(), c.command.as_str().into()))
            .collect();
        set(&file, "checks", CstInputValue::Object(checks));
    }
    match accepted.verify {
        Some(true) => set(&file, "verify", SKILL.into()),
        Some(false) => set(&file, "verify", CstInputValue::Null),
        None => {}
    }
    match accepted.fx_skill {
        Some(true) => set(&file, "fxSkill", FX_SKILL.into()),
        Some(false) => set(&file, "fxSkill", CstInputValue::Null),
        None => {}
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut text = root.to_string();
    if !text.ends_with('\n') {
        text.push('\n');
    }
    fs::write(path, text)?;
    Ok(())
}

fn set(file: &CstObject, name: &str, value: CstInputValue) {
    match file.get(name) {
        Some(prop) => prop.set_value(value),
        None => {
            file.append(name, value);
        }
    }
}

// Commits the worktree's tree as one commit on `base`, whose tip must still be `old`, and moves
// `base` to it. `retry` is the command to run again when something is in the way.
fn land_commit(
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

fn land(ctx: &Ctx, worktree: &Worktree) -> Result<Setup> {
    out::step(MESSAGE);
    if out::choose("Merge?", &["yes", "later"]) != Some('y') {
        out::waiting("the setup waits on branch fx/setup; `fx init` asks again");
        return Ok(Setup::Kept);
    }
    let root = &ctx.project.root;
    let (dir, base) = (&worktree.path, &worktree.base);
    let old = git(root, &["rev-parse", &format!("refs/heads/{base}")])?;
    if git(dir, &["rebase", "-q", &old]).is_err() {
        let _ = git(dir, &["rebase", "--abort"]);
        bail!(
            "{base} moved and the setup on {BRANCH} no longer applies to it; rebase it onto {base} in {}, then run `fx init` again",
            dir.display()
        );
    }
    let landed = land_commit(root, dir, base, &old, MESSAGE, "fx init")?;
    out::done(&format!(
        "set factory up as {} on {base}; push when you're ready",
        &landed[..landed.len().min(9)]
    ));
    Ok(Setup::Landed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings;
    use serde_json::json;

    fn found(name: &str, command: &str) -> Found {
        Found {
            name: name.into(),
            command: command.into(),
            found: "README.md".into(),
        }
    }

    #[test]
    fn refuses_an_empty_blank_or_repeated_proposal() {
        let rejected = |checks: Vec<Found>| {
            reports::Checks {
                setup: String::new(),
                checks,
            }
            .check()
            .unwrap_err()
        };
        assert!(rejected(vec![]).contains("empty"));
        assert!(rejected(vec![found(" ", "make")]).contains("name and a command"));
        assert!(rejected(vec![found("test", "")]).contains("name and a command"));
        assert!(
            rejected(vec![found("test", "make"), found("test", "make again")])
                .contains("two checks are named `test`")
        );
    }

    #[test]
    fn edits_keep_on_blank_and_drop_on_a_dash() {
        assert_eq!(edited("make", ""), Some("make".into()));
        assert_eq!(edited("make", " - "), None);
        assert_eq!(edited("make", " make test "), Some("make test".into()));

        let mut setup = "npm ci".to_string();
        let mut checks = vec![
            found("types", "tsc"),
            found("lint", "eslint"),
            found("test", "jest"),
        ];
        let mut answers = ["", "tsc --noEmit", "-"].into_iter();
        edit(&mut setup, &mut checks, &mut |_| {
            answers.next().map(String::from)
        });
        assert_eq!(setup, "npm ci");
        assert_eq!(
            checks,
            [found("types", "tsc --noEmit"), found("test", "jest")]
        );
        edit(&mut setup, &mut checks, &mut |_| None);
        assert_eq!(checks.len(), 2);
    }

    #[test]
    fn a_failing_check_is_fixed_or_dropped_and_the_rest_run() {
        let dir = std::env::temp_dir().join(format!("fx-init-checks-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let checks = vec![
            found("broken", "exit 3"),
            found("fine", "true"),
            found("flaky", "false"),
        ];
        let mut asked = Vec::new();
        let kept = run_checks(&dir, checks, &mut |c, _| {
            asked.push(c.name.clone());
            match c.name.as_str() {
                "broken" if c.command == "exit 3" => Failure::Fix("true".into()),
                _ => Failure::Drop,
            }
        })
        .unwrap();
        assert_eq!(asked, ["broken", "flaky"]);
        assert_eq!(kept, [found("broken", "true"), found("fine", "true")]);

        let stopped = run_checks(&dir, vec![found("bad", "false")], &mut |_, _| Failure::Stop);
        assert!(stopped.unwrap_err().to_string().contains("`bad` fails"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn renames_the_old_label_instead_of_creating_the_new_one() {
        let root = std::env::temp_dir().join(format!("fx-init-rename-{}", std::process::id()));
        fs::create_dir_all(root.join("openspec")).unwrap();
        let configured =
            json!({ "checks": { "test": "make" }, "verify": "verify", "fxSkill": "fx" });
        let others: Vec<String> = wanted_labels()
            .into_iter()
            .map(|(n, _)| n)
            .filter(|n| n != "fx: proposing" && n != "fx: parent")
            .collect();
        let with = |extra: &[&str]| -> Vec<String> {
            others
                .iter()
                .cloned()
                .chain(extra.iter().map(|l| l.to_string()))
                .collect()
        };

        let old_only = Missing::of(
            &root,
            Some(&configured),
            &with(&["fx: shaping", "fx: parent"]),
        );
        assert_eq!(old_only.rename, [("fx: shaping", "fx: proposing")]);
        assert!(old_only.labels.is_empty());

        let both = with(&["fx: shaping", "fx: proposing", "fx: parent"]);
        assert!(Missing::of(&root, Some(&configured), &both).none());

        let split_only = Missing::of(&root, Some(&configured), &with(&["fx: split"]));
        assert_eq!(split_only.rename, [("fx: split", "fx: parent")]);
        assert_eq!(split_only.labels.len(), 1);
        assert_eq!(split_only.labels[0].0, "fx: proposing");

        let split_and_parent = Missing::of(
            &root,
            Some(&configured),
            &with(&["fx: split", "fx: parent"]),
        );
        assert!(split_and_parent.rename.is_empty());
        assert_eq!(split_and_parent.labels.len(), 1);
        assert_eq!(split_and_parent.labels[0].0, "fx: proposing");

        let neither = Missing::of(&root, Some(&configured), &with(&[]));
        assert!(neither.rename.is_empty());
        let created: Vec<&str> = neither.labels.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(created, ["fx: parent", "fx: proposing"]);

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn works_out_what_is_missing_from_the_repository() {
        let root = std::env::temp_dir().join(format!("fx-init-missing-{}", std::process::id()));
        fs::create_dir_all(root.join("openspec")).unwrap();
        let all: Vec<String> = wanted_labels().into_iter().map(|(n, _)| n).collect();

        let bare = Missing::of(&root, None, &all);
        assert!(
            bare.checks && bare.verify && bare.fx_skill && !bare.openspec && bare.labels.is_empty()
        );

        let configured =
            json!({ "checks": { "test": "make" }, "verify": "verify", "fxSkill": "fx" });
        assert!(Missing::of(&root, Some(&configured), &all).none());
        let declined = json!({ "checks": { "test": "make" }, "verify": null, "fxSkill": null });
        assert!(Missing::of(&root, Some(&declined), &all).none());
        let shouted: Vec<String> = all.iter().map(|l| l.to_uppercase()).collect();
        assert!(Missing::of(&root, Some(&configured), &shouted).none());

        let few = &all[1..];
        let missing = Missing::of(&root, Some(&json!({ "checks": {} })), few);
        assert!(missing.checks && missing.labels.len() == 1 && missing.labels[0].0 == all[0]);

        fs::remove_dir_all(&root).unwrap();
        assert!(Missing::of(&root, Some(&configured), &all).openspec);
    }

    #[test]
    fn keeps_the_files_comments_keys_and_the_checks_order() {
        let dir = std::env::temp_dir().join(format!("fx-init-keep-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.jsonc");
        fs::write(
            &path,
            "{\n  // when checkpoints run\n  \"checkpoints\": \"after build\",\n  \"checks\": { \"old\": \"x\" }\n}\n",
        )
        .unwrap();
        let accepted = Accepted {
            setup: Some("npm ci".into()),
            checks: Some(vec![found("types", "tsc"), found("lint", "eslint")]),
            verify: Some(true),
            fx_skill: Some(true),
            ..Accepted::default()
        };
        write_settings(&path, &accepted).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("// when checkpoints run"), "{text}");
        let value: Value = jsonc_parser::parse_to_serde_value(&text, &JSONC).unwrap();
        assert_eq!(
            value.to_string(),
            r#"{"checkpoints":"after build","checks":{"types":"tsc","lint":"eslint"},"setup":"npm ci","verify":"verify","fxSkill":"fx"}"#
        );

        let before = text.clone();
        write_settings(&path, &Accepted::default()).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), before);

        let dropped = Accepted {
            setup: Some(String::new()),
            verify: Some(false),
            fx_skill: Some(false),
            ..Accepted::default()
        };
        write_settings(&path, &dropped).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let value: Value = jsonc_parser::parse_to_serde_value(&text, &JSONC).unwrap();
        assert_eq!(
            value.to_string(),
            r#"{"checkpoints":"after build","checks":{"types":"tsc","lint":"eslint"},"verify":null,"fxSkill":null}"#
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_missing_fx_skill_setting_is_offered() {
        let root = std::env::temp_dir().join(format!("fx-init-fxskill-{}", std::process::id()));
        fs::create_dir_all(root.join("openspec")).unwrap();
        let all: Vec<String> = wanted_labels().into_iter().map(|(n, _)| n).collect();
        let without = json!({ "checks": { "test": "make" }, "verify": "verify" });
        let missing = Missing::of(&root, Some(&without), &all);
        assert!(missing.fx_skill && !missing.none());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn writes_the_fx_skill_and_points_to_it_once() {
        let dir = std::env::temp_dir().join(format!("fx-init-pointer-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        write_fx_skill(&dir).unwrap();
        assert!(
            fs::read_to_string(dir.join(".claude/skills/fx/SKILL.md"))
                .unwrap()
                .contains("name: fx")
        );
        assert_eq!(
            fs::read_to_string(dir.join(AGENTS)).unwrap(),
            AGENTS_POINTER
        );
        write_fx_skill(&dir).unwrap();
        assert_eq!(
            fs::read_to_string(dir.join(AGENTS)).unwrap(),
            AGENTS_POINTER
        );

        fs::write(dir.join(AGENTS), "# Agents\n\nBe kind.\n").unwrap();
        write_fx_skill(&dir).unwrap();
        assert_eq!(
            fs::read_to_string(dir.join(AGENTS)).unwrap(),
            format!("# Agents\n\nBe kind.\n\n{AGENTS_POINTER}")
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn labels_cover_every_stage_needs_you_and_every_kind() {
        let names: Vec<String> = wanted_labels().into_iter().map(|(n, _)| n).collect();
        assert_eq!(names.len(), Phase::ALL.len() + 1 + Kind::ALL.len());
        assert!(names.contains(&"fx: needs you".to_string()) && names.contains(&"bug".to_string()));
    }

    #[test]
    fn settings_are_read_back_by_the_loader() {
        let dir = std::env::temp_dir().join(format!("fx-init-write-{}", std::process::id()));
        let path = dir.join(SETTINGS);
        let accepted = Accepted {
            setup: Some(String::new()),
            checks: Some(vec![found("test", "make test")]),
            ..Accepted::default()
        };
        write_settings(&path, &accepted).unwrap();
        let project = crate::project::Project {
            root: dir.clone(),
            repo: "o/n".into(),
            home: dir.clone(),
        };
        let loaded = settings::load(&project).unwrap();
        assert_eq!(loaded.settings.checks(), [("test", "make test")]);
        fs::remove_dir_all(dir).unwrap();
    }
}
