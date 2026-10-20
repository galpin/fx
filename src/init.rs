use crate::acp;
use crate::bot::{self, Ended, Job, Report};
use crate::drive::{commit, shell, tail};
use crate::gh::{NEEDS_YOU, Phase};
use crate::git::git;
use crate::merge::land_commit;
use crate::report::{self as reports, Kind, Outcome, Role, Stage};
use crate::settings::JSONC;
use crate::{Ctx, out};
use anyhow::{Result, bail};
use jsonc_parser::cst::{CstInputValue, CstObject, CstRootNode};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

const FINDER: &str = include_str!("../briefs/verifier-init.md");
const SKILLER: &str = include_str!("../briefs/verifier-skill.md");
const BRANCH: &str = "fx/setup";
const SKILL: &str = "verify";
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

#[derive(Clone, Debug, PartialEq)]
struct Check {
    name: String,
    command: String,
}

#[derive(Debug, PartialEq)]
struct Missing {
    checks: bool,
    openspec: bool,
    labels: Vec<(String, &'static str)>,
    verify: bool,
}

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
        Missing {
            checks: !has("checks")
                .and_then(Value::as_object)
                .is_some_and(|c| !c.is_empty()),
            openspec: !root.join("openspec").is_dir(),
            labels: wanted_labels()
                .into_iter()
                .filter(|(name, _)| !existing.contains(name))
                .collect(),
            verify: !has("verify").is_some_and(Value::is_string),
        }
    }

    fn none(&self) -> bool {
        !self.checks && !self.openspec && self.labels.is_empty() && !self.verify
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

// What the person confirmed, to be laid over the settings file.
#[derive(Default)]
struct Accepted {
    setup_and_checks: Option<(String, Vec<Check>)>,
    verify: bool,
}

// A worktree of the current branch, made when something first needs it.
struct Worktree {
    path: PathBuf,
    base: String,
    made: bool,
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

    // Makes the worktree on first use and runs `setup` in it.
    fn get(&mut self, ctx: &Ctx, setup: &str) -> Result<&Path> {
        if !self.made {
            let root = &ctx.project.root;
            self.remove(root)?;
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
            if !setup.trim().is_empty() {
                out::step(&format!("setting up the worktree: {setup}"));
                let (ok, output) = shell(&self.path, setup)?;
                if !ok {
                    bail!(
                        "setup `{setup}` failed in a clean worktree:\n{}\nFix the command, then run `fx init` again.",
                        tail(&output, FAILURE_OUTPUT)
                    );
                }
            }
        }
        Ok(&self.path)
    }
}

pub fn init(ctx: &Ctx) -> Result<()> {
    environment(ctx)?;
    let missing = Missing::find(ctx, &ctx.gh.labels()?);
    if missing.none() {
        out::done("everything is set up; nothing to do");
        return Ok(());
    }
    if !out::can_ask() {
        bail!("`fx init` asks you what to set up, so run it at a terminal");
    }
    let mut worktree = Worktree::new(ctx)?;
    let kept = setup(ctx, &missing, &mut worktree);
    if !matches!(kept, Ok(true)) {
        let _ = worktree.remove(&ctx.project.root);
    }
    kept.map(|_| ())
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
    let settings = &ctx.settings.settings;
    let tier = bot::tier(ctx, Role::Verifier);
    let transcript = ctx.project.transcript(0, "init-agent")?;
    let mut failures = Vec::new();
    for model in settings.tiers.models(tier) {
        let (agent_name, model_name) = model
            .split_once('/')
            .ok_or_else(|| anyhow::anyhow!("model `{model}` must be `agent/model`"))?;
        match acp::converse(
            &settings.agents[agent_name],
            model_name,
            &ctx.project.root,
            &transcript,
            "Reply with the word ok.".into(),
            true,
            |_| None,
        ) {
            Ok(_) => return Ok(()),
            Err(e) => failures.push(format!("{model}: {e:#}")),
        }
    }
    bail!(
        "the coding agent does not start for any model in the `{}` tier:\n{}\nInstall the agent and sign in to it, or fix the tier's `models` with `fx settings`.",
        tier.name(),
        failures.join("\n")
    )
}

// Returns whether the worktree stays for a later `fx init`.
fn setup(ctx: &Ctx, missing: &Missing, worktree: &mut Worktree) -> Result<bool> {
    let mut accepted = Accepted::default();
    let existing = &ctx.settings.settings;
    if missing.checks {
        let (setup, checks) = find_checks(ctx, worktree)?;
        accepted.setup_and_checks = Some((setup, checks));
    }
    let setup_command = accepted
        .setup_and_checks
        .as_ref()
        .map_or(existing.setup.as_str(), |(setup, _)| setup.as_str())
        .to_string();

    if missing.openspec {
        if out::choose("Set up OpenSpec with `openspec init`?", &["yes", "no"]) != Some('y') {
            bail!(
                "factory needs OpenSpec to write and approve designs; run `fx init` again and say yes, or run `openspec init` yourself"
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
        out::done("set up OpenSpec");
    }
    if !missing.labels.is_empty() {
        let question = format!(
            "Create factory's {} missing labels on GitHub?",
            missing.labels.len()
        );
        if out::choose(&question, &["yes", "no"]) != Some('y') {
            bail!(
                "factory marks each issue's stage with labels on GitHub; run `fx init` again and say yes"
            );
        }
        for (name, colour) in &missing.labels {
            ctx.gh.create_label(name, colour)?;
        }
        out::done(&format!("created {} labels", missing.labels.len()));
    }
    if missing.verify {
        out::detail(
            "Without a verify skill your checks are the only proof a change works, and the shaper can't reproduce a bug in the real app.",
        );
        if out::choose("Have the verifier write a verify skill?", &["yes", "no"]) == Some('y') {
            let dir = worktree.get(ctx, &setup_command)?.to_path_buf();
            accepted.verify = write_skill(ctx, &dir)?;
        }
    }

    if !worktree.made {
        return Ok(false);
    }
    let dir = worktree.path.clone();
    write_settings(&dir.join(SETTINGS), &accepted)?;
    commit(&dir, MESSAGE)?;
    if git(
        &dir,
        &["rev-list", "--count", &format!("{}..HEAD", worktree.base)],
    )? == "0"
    {
        out::done("nothing to change");
        return Ok(false);
    }
    land(ctx, worktree)
}

fn find_checks(ctx: &Ctx, worktree: &mut Worktree) -> Result<(String, Vec<Check>)> {
    out::step("reading the project to find its checks");
    let skills = bot::skill_list(ctx, Role::Verifier)?;
    let job = Job {
        issue: 0,
        role: Role::Verifier,
        stage: Stage::Init,
        tier: bot::tier(ctx, Role::Verifier),
        cwd: &ctx.project.root,
        brief: bot::render(
            FINDER,
            &[("repo", ctx.project.repo.as_str()), ("skills", &skills)],
        ),
        read_only: true,
    };
    let found = match bot::run::<reports::Checks>(ctx, job)? {
        Ok(found) => found,
        Err(stuck) => bail!("{stuck}\nRun `fx init` again."),
    };
    for check in &found.checks {
        out::step(&format!("{}: {}", check.name, check.command));
        out::detail(&format!("found in {}", check.found));
    }
    let dir = worktree.get(ctx, &found.setup)?;
    let checks = found
        .checks
        .into_iter()
        .map(|c| Check {
            name: c.name,
            command: c.command,
        })
        .collect();
    let mut setup = found.setup;
    let mut checks = run_checks(dir, checks, &mut |check, output| {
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
    })?;
    out::heading("The setup and checks");
    show(&setup, &checks);
    if out::choose("Use these?", &["yes", "edit"]) == Some('e') {
        edit(&mut setup, &mut checks, &mut |prompt| out::ask(prompt));
        show(&setup, &checks);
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

// Runs each check, asking `on_failure` what to do with one that fails.
fn run_checks(
    dir: &Path,
    checks: Vec<Check>,
    on_failure: &mut dyn FnMut(&Check, &str) -> Failure,
) -> Result<Vec<Check>> {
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

fn show(setup: &str, checks: &[Check]) {
    if !setup.is_empty() {
        out::step(&format!("setup: {setup}"));
    }
    for check in checks {
        out::step(&format!("{}: {}", check.name, check.command));
    }
}

// A blank answer keeps `current`, and `-` drops it.
fn edited(current: &str, answer: &str) -> Option<String> {
    match answer.trim() {
        "" => Some(current.to_string()),
        "-" => None,
        new => Some(new.to_string()),
    }
}

fn edit(setup: &mut String, checks: &mut Vec<Check>, ask: &mut dyn FnMut(&str) -> Option<String>) {
    let mut line = |label: &str, current: &str| -> Option<String> {
        let answer = ask(&format!("{label} [{current}] (blank keeps, - drops):"));
        edited(current, &answer.unwrap_or_default())
    };
    *setup = line("setup", setup).unwrap_or_default();
    *checks = checks
        .iter()
        .filter_map(|check| {
            Some(Check {
                name: check.name.clone(),
                command: line(&check.name, &check.command)?,
            })
        })
        .collect();
}

fn write_skill(ctx: &Ctx, dir: &Path) -> Result<bool> {
    out::step("having the verifier write the verify skill");
    let skills = bot::skill_list(ctx, Role::Verifier)?;
    let job = Job {
        issue: 0,
        role: Role::Verifier,
        stage: Stage::Init,
        tier: bot::tier(ctx, Role::Verifier),
        cwd: dir,
        brief: bot::render(
            SKILLER,
            &[("repo", ctx.project.repo.as_str()), ("skills", &skills)],
        ),
        read_only: false,
    };
    match bot::run::<reports::Step>(ctx, job)? {
        Ok(step)
            if step.outcome == Outcome::Done
                && dir
                    .join(".claude/skills")
                    .join(SKILL)
                    .join("SKILL.md")
                    .is_file() =>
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
    if let Some((setup, checks)) = &accepted.setup_and_checks {
        if !setup.is_empty() {
            set(&file, "setup", setup.as_str().into());
        }
        let checks = checks
            .iter()
            .map(|c| (c.name.clone(), c.command.as_str().into()))
            .collect();
        set(&file, "checks", CstInputValue::Object(checks));
    }
    if accepted.verify {
        set(&file, "verify", SKILL.into());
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

fn land(ctx: &Ctx, worktree: &Worktree) -> Result<bool> {
    out::step(MESSAGE);
    if out::choose("Merge?", &["yes", "later"]) != Some('y') {
        out::waiting("the setup waits on branch fx/setup; `fx init` asks again");
        return Ok(true);
    }
    let root = &ctx.project.root;
    let (dir, base) = (&worktree.path, &worktree.base);
    let old = git(root, &["rev-parse", &format!("refs/heads/{base}")])?;
    if git(dir, &["rebase", "-q", &old]).is_err() {
        let _ = git(dir, &["rebase", "--abort"]);
        bail!("{base} moved and the setup no longer applies to it; run `fx init` again");
    }
    let landed = land_commit(root, dir, base, &old, MESSAGE, "fx init")?;
    out::done(&format!(
        "set factory up as {} on {base}; push when you're ready",
        &landed[..landed.len().min(9)]
    ));
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings;
    use serde_json::json;

    fn found(name: &str, command: &str) -> reports::Found {
        reports::Found {
            name: name.into(),
            command: command.into(),
            found: "README.md".into(),
        }
    }

    fn check(name: &str, command: &str) -> Check {
        Check {
            name: name.into(),
            command: command.into(),
        }
    }

    #[test]
    fn refuses_an_empty_blank_or_repeated_proposal() {
        let rejected = |checks: Vec<reports::Found>| {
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
            check("types", "tsc"),
            check("lint", "eslint"),
            check("test", "jest"),
        ];
        let mut answers = ["", "tsc --noEmit", "-"].into_iter();
        edit(&mut setup, &mut checks, &mut |_| {
            answers.next().map(String::from)
        });
        assert_eq!(setup, "npm ci");
        assert_eq!(
            checks,
            [check("types", "tsc --noEmit"), check("test", "jest")]
        );
        edit(&mut setup, &mut checks, &mut |_| None);
        assert_eq!(checks.len(), 2);
    }

    #[test]
    fn a_failing_check_is_fixed_or_dropped_and_the_rest_run() {
        let dir = std::env::temp_dir().join(format!("fx-init-checks-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let checks = vec![
            check("broken", "exit 3"),
            check("fine", "true"),
            check("flaky", "false"),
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
        assert_eq!(kept, [check("broken", "true"), check("fine", "true")]);

        let stopped = run_checks(&dir, vec![check("bad", "false")], &mut |_, _| Failure::Stop);
        assert!(stopped.unwrap_err().to_string().contains("`bad` fails"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn works_out_what_is_missing_from_the_repository() {
        let root = std::env::temp_dir().join(format!("fx-init-missing-{}", std::process::id()));
        fs::create_dir_all(root.join("openspec")).unwrap();
        let all: Vec<String> = wanted_labels().into_iter().map(|(n, _)| n).collect();

        let bare = Missing::of(&root, None, &all);
        assert!(bare.checks && bare.verify && !bare.openspec && bare.labels.is_empty());

        let configured = json!({ "checks": { "test": "make" }, "verify": "verify" });
        assert!(Missing::of(&root, Some(&configured), &all).none());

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
            setup_and_checks: Some((
                "npm ci".into(),
                vec![check("types", "tsc"), check("lint", "eslint")],
            )),
            verify: true,
        };
        write_settings(&path, &accepted).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("// when checkpoints run"), "{text}");
        let value: Value = jsonc_parser::parse_to_serde_value(&text, &JSONC).unwrap();
        assert_eq!(
            value.to_string(),
            r#"{"checkpoints":"after build","checks":{"types":"tsc","lint":"eslint"},"setup":"npm ci","verify":"verify"}"#
        );

        let before = text.clone();
        write_settings(&path, &Accepted::default()).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), before);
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
            setup_and_checks: Some(("".into(), vec![check("test", "make test")])),
            verify: false,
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
